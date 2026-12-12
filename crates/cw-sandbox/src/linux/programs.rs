//! What a team's command is let into of the server's `PATH` (`programs`,
//! `rustup`) and what a command could have written (`commands_write`), which
//! lets in nothing: told by the marks in the data folder (`marks`, `mark`)
//! each folder commands ran in leaves, by its real path (`own_name`) and by
//! its inode (`inode_name`: by its birth time, which a move within its file
//! system keeps; on overlayfs or without one, by its device). The cache's own
//! folders (`own_folders`, resolved once per command and passed down, so the
//! tests use a temporary one) hold only what a command keeps: the user may
//! clear them; one there still counts its folder written (0.4.1 kept no
//! marks; legacy(0.4.1): remove at consolidation). A mark is never removed.

use std::ffi::OsString;
use std::os::unix::fs::{MetadataExt, PermissionsExt};
use std::path::{Path, PathBuf};

use crate::{allowed, grantable};

/// The folder of every command's [`super::own_folder`].
pub(super) fn own_folders() -> Option<PathBuf> {
    let cache = std::env::var_os("XDG_CACHE_HOME")
        .map(PathBuf::from)
        .filter(|cache| cache.is_absolute())
        .or_else(|| std::env::home_dir().map(|home| home.join(".cache")))?;
    Some(cache.join("cardwave").join("commands"))
}

/// The name of the [`super::own_folder`] of commands in the real path `folder`.
pub(super) fn own_name(folder: &Path) -> String {
    crate::path_hash(folder.as_os_str().as_encoded_bytes(), 16)
}

/// The folder of the marks of the data folder `data` (its real path).
fn marks(data: &Path) -> Option<PathBuf> {
    Some(data.canonicalize().ok()?.join("commands"))
}

/// The name of the inode mark of the folder open as `handle` (`O_PATH` will
/// do), the same for `mark` and `commands_write`.
fn inode_name(handle: &std::fs::File) -> std::io::Result<String> {
    use std::os::fd::AsRawFd;
    let folder = handle.metadata()?;
    let mut system = std::mem::MaybeUninit::<libc::statfs>::uninit();
    // SAFETY: the handle is open for this call; `system` is written whole on 0.
    if unsafe { libc::fstatfs(handle.as_raw_fd(), system.as_mut_ptr()) } != 0 {
        return Err(std::io::Error::last_os_error());
    }
    // SAFETY: fstatfs returned 0.
    let overlay = unsafe { system.assume_init() }.f_type == libc::OVERLAYFS_SUPER_MAGIC;
    let born = folder.created().ok().and_then(|born| {
        let born = born.duration_since(std::time::UNIX_EPOCH).ok()?;
        Some(born.as_nanos())
    });
    Ok(inode_mark(overlay, born, folder.dev(), folder.ino()))
}

/// The inode mark's name: by inode and birth time, which a move keeps and a
/// reused inode does not (a later folder with that number is not counted
/// written, so a program folder the user makes later is let in); on overlayfs
/// (a new birth time at a command's first write) or where no birth time is
/// kept, by device and inode.
fn inode_mark(overlay: bool, born: Option<u128>, dev: u64, ino: u64) -> String {
    match born.filter(|_| !overlay) {
        Some(born) => format!("i-{ino}-b{born}"),
        None => format!("i-{dev}-{ino}"),
    }
}

/// Marks the real path `folder`, open as `handle` (the path read from it),
/// as one commands run in, in `data`'s marks, by its path and its inode:
/// before the command starts, so no write of its is ever unmarked.
pub(super) fn mark(folder: &Path, handle: &std::fs::File, data: &Path) -> anyhow::Result<()> {
    use anyhow::Context;
    let marks = marks(data).context("no data folder for the command's mark")?;
    std::fs::create_dir_all(&marks).context("no folder for the command's mark")?;
    std::fs::set_permissions(&marks, std::fs::Permissions::from_mode(0o700))
        .context("the commands' marks cannot be kept to the user")?;
    let inode = inode_name(handle).context("the command's folder is not there")?;
    for name in [own_name(folder), inode] {
        std::fs::write(marks.join(name), "").context("the command's folder cannot be marked")?;
    }
    Ok(())
}

/// Whether a command could have set where `path` leads or what is there: a
/// link on the way, or its end, stands in a folder a command ran in, told by
/// its mark in the data folder `data`, or in the own folders `own` (see
/// [`own_folders`]). Where that cannot be read, yes.
pub(super) fn commands_write(path: &Path, data: &Path, own: &Path) -> bool {
    let own = own.canonicalize().ok();
    let (Some(own), Some(marks)) = (own, marks(data)) else {
        return true;
    };
    // Unreadable: written.
    let marked = |name: String| marks.join(name).try_exists().unwrap_or(true);
    let inode_marked = |folder: &Path| {
        use std::os::unix::fs::OpenOptionsExt;
        let opened = std::fs::OpenOptions::new()
            .read(true)
            .custom_flags(libc::O_PATH | libc::O_CLOEXEC)
            .open(folder);
        match opened.and_then(|handle| inode_name(&handle)) {
            Ok(name) => marked(name),
            Err(error) => error.kind() != std::io::ErrorKind::NotFound,
        }
    };
    // A folder commands ran in before marks were kept has its own folder alone.
    // legacy(0.4.1): remove at consolidation.
    let owned = |folder: &Path| own.join(own_name(folder)).try_exists().unwrap_or(true);
    let written = |place: &Path| {
        place.starts_with(&own)
            || place
                .ancestors()
                .any(|folder| marked(own_name(folder)) || inode_marked(folder) || owned(folder))
    };
    let parts = |path: &Path| -> Vec<OsString> {
        let parts = path.components().rev();
        parts.map(|part| part.as_os_str().to_owned()).collect()
    };
    let mut place = PathBuf::from("/");
    let mut rest = parts(path);
    let mut links = 0;
    while let Some(part) = rest.pop() {
        if part == "." {
            continue;
        }
        if part == ".." {
            place.pop();
            continue;
        }
        let next = place.join(part);
        match std::fs::read_link(&next) {
            Ok(target) => {
                links += 1;
                // 40: the kernel's most.
                if links > 40 || written(&place) {
                    return true;
                }
                rest.extend(parts(&target));
            }
            Err(_) => place = next,
        }
    }
    written(&place)
}

/// A folder of the server's `PATH` let in, and what its programs' links lead
/// to (npm's to `lib/node_modules/npm`, pipx's to its venvs; see [`needed`]).
pub(super) struct Granted {
    pub(super) folder: PathBuf,
    /// Whether a command could have written it (see [`commands_write`]): it
    /// lets in nothing.
    pub(super) written: bool,
    pub(super) needs: Vec<PathBuf>,
}

/// The folders of the server's `PATH` a team's command may use; `own` the
/// own folders (see [`commands_write`]).
pub(super) fn programs(data: &Path, own: &Path) -> Vec<Granted> {
    let Some(path) = std::env::var_os("PATH") else {
        return Vec::new();
    };
    std::env::split_paths(&path)
        .filter(|folder| folder.is_absolute() && grantable(folder, data))
        .map(|folder| {
            let mut needs: Vec<PathBuf> = std::fs::read_dir(&folder)
                .into_iter()
                .flatten()
                .flatten()
                .filter(|entry| entry.file_type().is_ok_and(|kind| kind.is_symlink()))
                .filter_map(|entry| {
                    let target = entry.path().canonicalize().ok()?;
                    (runs(&target) && !commands_write(&entry.path(), data, own)).then_some(target)
                })
                .filter_map(|target| needed(&target))
                .filter(|needed| {
                    let folder = match needed.is_dir() {
                        true => needed.as_path(),
                        false => needed.parent().unwrap_or(needed),
                    };
                    allowed(folder, data) && !holds_home(needed)
                })
                .collect();
            needs.sort();
            needs.dedup();
            Granted {
                written: commands_write(&folder, data, own),
                folder,
                needs,
            }
        })
        .collect()
}

/// What a program's link in a granted folder needs let in, by the real path
/// it leads to: the package it is of (npm's `node_modules/<name>` or
/// `node_modules/@<scope>/<name>`, however deep the file, a Python venv holding `pyvenv.cfg`), else that file alone.
fn needed(target: &Path) -> Option<PathBuf> {
    let named = |folder: &Path, starts: char| {
        folder
            .file_name()
            .is_some_and(|name| name.to_string_lossy().starts_with(starts))
    };
    let modules = |folder: Option<&Path>| {
        folder.is_some_and(|folder| folder.file_name() == Some("node_modules".as_ref()))
    };
    // Neither a scope nor a `.bin` beside the packages is one.
    let package = target.ancestors().skip(1).find(|folder| {
        let up = folder.parent();
        !named(folder, '@')
            && !named(folder, '.')
            && (modules(up) || up.is_some_and(|up| named(up, '@') && modules(up.parent())))
    });
    let venv = target.parent()?.parent()?;
    Some(match package {
        Some(package) => package.to_path_buf(),
        None if venv.join("pyvenv.cfg").is_file() => venv.to_path_buf(),
        None => target.to_path_buf(),
    })
}

/// Whether `target` is a program: a file one may run, no folder.
fn runs(target: &Path) -> bool {
    std::fs::metadata(target)
        .is_ok_and(|kind| kind.is_file() && kind.permissions().mode() & 0o111 != 0)
}

/// Whether `folder` is the user's home folder or holds it.
fn holds_home(folder: &Path) -> bool {
    std::env::home_dir()
        .and_then(|home| home.canonicalize().ok())
        .is_some_and(|home| home.starts_with(folder))
}

/// Rustup's own folder where a granted folder holds `rustup`: its programs
/// there are links to it, which finds the toolchains in `RUSTUP_HOME`.
pub(super) fn rustup(granted: &[Granted]) -> Option<PathBuf> {
    granted
        .iter()
        .find(|granted| !granted.written && granted.folder.join("rustup").is_file())?;
    std::env::var_os("RUSTUP_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::home_dir().map(|home| home.join(".rustup")))
        .filter(|folder| folder.is_dir())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A test's commands keep their own folders in the build's folder (`.cargo/config.toml`'s
    /// Linux `runner`), never in the user's real cache folder.
    #[test]
    fn a_tests_own_folders_are_outside_the_users_cache() {
        let own = own_folders().unwrap();
        let home = std::env::home_dir().unwrap();
        assert!(!own.starts_with(home.join(".cache")), "{}", own.display());
    }

    /// A link's package is let in only where it is one; else its file alone.
    #[test]
    fn a_programs_link_lets_in_its_package_or_its_file_alone() {
        let scratch = tempfile::tempdir().unwrap();
        let root = scratch.path();
        let file = |path: &str| {
            let path = root.join(path);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(&path, "").unwrap();
            path
        };
        let tool = file("Documents/tools/x");
        let npm = file("lib/node_modules/npm/bin/npm-cli.js");
        let black = file("venvs/black/bin/black");
        file("venvs/black/pyvenv.cfg");
        assert_eq!(needed(&tool), Some(tool.clone()));
        assert_eq!(needed(&npm), Some(root.join("lib/node_modules/npm")));
        assert_eq!(needed(&black), Some(root.join("venvs/black")));
    }

    /// The inode mark by the file system: by birth time where one is kept,
    /// by device on overlayfs or without one.
    #[test]
    fn a_folders_inode_mark_is_named_by_its_file_system() {
        assert_eq!(inode_mark(false, Some(7), 3, 5), "i-5-b7");
        assert_eq!(inode_mark(true, Some(7), 3, 5), "i-3-5");
        assert_eq!(inode_mark(false, None, 3, 5), "i-3-5");
        assert_eq!(inode_mark(true, None, 3, 5), "i-3-5");
    }

    /// A folder marked by its inode mark alone counts as written.
    #[test]
    fn a_folder_marked_by_its_inode_alone_counts_as_written() {
        let scratch = tempfile::tempdir().unwrap();
        let root = scratch.path();
        let (folder, data, own) = (root.join("work"), root.join("data"), root.join("own"));
        std::fs::create_dir_all(&folder).unwrap();
        std::fs::create_dir_all(data.join("commands")).unwrap();
        // Else nothing can be told and all counts as written.
        std::fs::create_dir_all(&own).unwrap();
        let unmarked = commands_write(&folder, &data, &own);
        let name = inode_name(&std::fs::File::open(&folder).unwrap()).unwrap();
        std::fs::write(data.join("commands").join(name), "").unwrap();
        let marked = commands_write(&folder, &data, &own);
        assert_eq!((unmarked, marked), (false, true));
    }

    /// A folder commands ran in before marks were kept (0.4.1) is told by its
    /// own folder alone, and counts as written. legacy(0.4.1): remove at
    /// consolidation.
    #[test]
    fn a_folder_with_its_own_folder_alone_counts_as_written() {
        let scratch = tempfile::tempdir().unwrap();
        let root = scratch.path();
        let (folder, data, own) = (root.join("work"), root.join("data"), root.join("own"));
        std::fs::create_dir_all(&folder).unwrap();
        std::fs::create_dir_all(data.join("commands")).unwrap();
        std::fs::create_dir_all(&own).unwrap();
        let unmarked = commands_write(&folder, &data, &own);
        let folder = folder.canonicalize().unwrap();
        std::fs::create_dir_all(own.join(own_name(&folder))).unwrap();
        let owned = commands_write(&folder, &data, &own);
        assert_eq!((unmarked, owned), (false, true));
    }
}
