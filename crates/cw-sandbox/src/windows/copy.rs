//! A copy of a folder of programs in `Program Files` that a container may
//! not reach (as Node.js's installer leaves it), in the temporary folder,
//! named by the folder's hash and stamped with what it was copied from.

use std::collections::BTreeMap;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use anyhow::{bail, ensure};
use windows_sys::Win32::Storage::FileSystem::{FILE_GENERIC_EXECUTE, FILE_GENERIC_READ};

use super::Capability;
use super::acl::let_in;

/// The most a folder of programs is copied at.
const COPY_LIMIT: u64 = 512 << 20;

/// The file of a copied folder that says what it was copied from.
const STAMP: &str = ".cardwave-copy";

/// What the files of `folder` and all it holds take together; none where it
/// cannot be copied: over `limit`, or it holds a link that leads to no file
/// (a junction).
fn size(folder: &Path, limit: u64) -> std::io::Result<Option<u64>> {
    let mut all = 0;
    for entry in std::fs::read_dir(folder)? {
        let entry = entry?;
        let kind = entry.file_type()?;
        let more = if kind.is_dir() {
            size(&entry.path(), limit - all)?
        } else if kind.is_symlink() {
            std::fs::metadata(entry.path())
                .ok()
                .filter(std::fs::Metadata::is_file)
                .map(|file| file.len())
        } else {
            Some(entry.metadata()?.len())
        };
        all = match more.map(|more| all + more) {
            Some(sum) if sum <= limit => sum,
            _ => return Ok(None),
        };
    }
    Ok(Some(all))
}

/// `from` with all it holds, copied to `to`.
fn copy_all(from: &Path, to: &Path) -> std::io::Result<()> {
    std::fs::create_dir_all(to)?;
    for entry in std::fs::read_dir(from)? {
        let entry = entry?;
        let target = to.join(entry.file_name());
        match entry.file_type()?.is_dir() {
            true => copy_all(&entry.path(), &target)?,
            false => std::fs::copy(entry.path(), target).map(drop)?,
        }
    }
    Ok(())
}

/// A copy of `folder` that [`super::PROGRAMS`] reaches, made anew where the
/// folder's own files or the size of its whole tree changed since (an
/// update inside a subfolder), or some of the copy's files are gone (the
/// temporary folder was cleaned), unless a command still runs from it.
/// Refused over [`COPY_LIMIT`], for a junction and for a subfolder that may
/// not be read; a refused folder is walked again only once its own files
/// change. `PATH` may spell a folder in several cases: it is one.
pub(super) fn copied(folder: &Path, programs: &Capability) -> anyhow::Result<PathBuf> {
    static REFUSED: Mutex<BTreeMap<String, String>> = Mutex::new(BTreeMap::new());
    let spelled = folder.to_string_lossy().to_lowercase();
    let mut stamp = format!("{spelled}\n");
    let mut files: Vec<_> = std::fs::read_dir(folder)?.flatten().collect();
    files.sort_by_key(|entry| entry.file_name());
    for entry in files {
        let data = entry.metadata()?;
        let changed = data.modified()?.duration_since(std::time::UNIX_EPOCH)?;
        let name = entry.file_name();
        stamp += &format!("{} {} {}\n", name.display(), data.len(), changed.as_secs());
    }
    let refused = cw_core::lock(&REFUSED).get(&spelled) == Some(&stamp);
    ensure!(!refused, "the folder could not be copied before");
    let total = match size(folder, COPY_LIMIT) {
        Err(error) if error.kind() == ErrorKind::PermissionDenied => None,
        walked => walked?,
    };
    let Some(total) = total else {
        cw_core::lock(&REFUSED).insert(spelled, stamp);
        bail!("the folder is too big to copy, holds a junction or may not be read");
    };
    stamp += &format!("{total}\n");
    let copies = std::env::temp_dir().join("cardwave-programs");
    std::fs::create_dir_all(&copies)?;
    let_in(
        &copies,
        programs.0,
        FILE_GENERIC_READ | FILE_GENERIC_EXECUTE,
    )?;
    let hash = crate::path_hash(&spelled, 8);
    let copy = copies.join(&hash);
    let held = std::fs::read_to_string(copy.join(STAMP)).ok();
    if held.as_ref() == Some(&stamp) {
        let whole = total + stamp.len() as u64;
        if size(&copy, whole).ok().flatten() == Some(whole) {
            return Ok(copy);
        }
    }
    let old = copies.join(format!("{hash}.old"));
    // Not there as a rule; what cannot be removed makes the rename below fail.
    let _ = std::fs::remove_dir_all(&old);
    // A folder a command runs from cannot be renamed: it stays until that ended.
    if copy.exists() && std::fs::rename(&copy, &old).is_err() && held.is_some() {
        return Ok(copy);
    }
    // Ignored: what is left of it is removed at the next copy.
    let _ = std::fs::remove_dir_all(&old);
    copy_all(folder, &copy)?;
    std::fs::write(copy.join(STAMP), stamp)?;
    Ok(copy)
}
