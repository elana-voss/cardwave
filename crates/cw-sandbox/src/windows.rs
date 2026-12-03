//! The Windows sandbox: an AppContainer, a job and cmd.exe (the module's
//! parent says what it reaches); `written` judges what a command could have
//! written, which opens nothing.

use std::collections::BTreeMap;
use std::ffi::OsStr;
use std::io::{ErrorKind, PipeReader};
use std::os::windows::ffi::OsStrExt;
use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};
use std::path::{Path, PathBuf};
use std::ptr::{null, null_mut};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

use anyhow::{Context, bail, ensure};
use windows_sys::Win32::Foundation::{
    ERROR_ALREADY_EXISTS, HANDLE, HANDLE_FLAG_INHERIT, LocalFree, SetHandleInformation,
    WAIT_TIMEOUT,
};
use windows_sys::Win32::Globalization::{CP_OEMCP, MultiByteToWideChar};
use windows_sys::Win32::Security::Authorization::{ConvertSidToStringSidW, ConvertStringSidToSidW};
use windows_sys::Win32::Security::Authorization::{
    EXPLICIT_ACCESS_W, GRANT_ACCESS, GetNamedSecurityInfoW, SE_FILE_OBJECT, SetEntriesInAclW,
    SetNamedSecurityInfoW, TRUSTEE_IS_SID, TRUSTEE_IS_WELL_KNOWN_GROUP, TRUSTEE_W,
};
use windows_sys::Win32::Security::Isolation::{
    CreateAppContainerProfile, DeriveAppContainerSidFromAppContainerName, GetAppContainerFolderPath,
};
use windows_sys::Win32::Security::{
    ACCESS_ALLOWED_ACE, ACL, DACL_SECURITY_INFORMATION, DeriveCapabilitySidsFromName, EqualSid,
    FreeSid, GetAce, PSECURITY_DESCRIPTOR, PSID, SECURITY_CAPABILITIES, SID_AND_ATTRIBUTES,
    SUB_CONTAINERS_AND_OBJECTS_INHERIT,
};
use windows_sys::Win32::Storage::FileSystem::{
    FILE_ALL_ACCESS, FILE_GENERIC_EXECUTE, FILE_GENERIC_READ,
};
use windows_sys::Win32::System::Com::CoTaskMemFree;
use windows_sys::Win32::System::JobObjects::{
    AssignProcessToJobObject, CreateJobObjectW, JOB_OBJECT_LIMIT_JOB_MEMORY,
    JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE, JOBOBJECT_EXTENDED_LIMIT_INFORMATION,
    JobObjectExtendedLimitInformation, SetInformationJobObject, TerminateJobObject,
};
use windows_sys::Win32::System::Threading::{
    CREATE_NO_WINDOW, CREATE_SUSPENDED, CREATE_UNICODE_ENVIRONMENT, CreateProcessW,
    DeleteProcThreadAttributeList, EXTENDED_STARTUPINFO_PRESENT, GetExitCodeProcess,
    InitializeProcThreadAttributeList, LPPROC_THREAD_ATTRIBUTE_LIST,
    PROC_THREAD_ATTRIBUTE_HANDLE_LIST, PROC_THREAD_ATTRIBUTE_SECURITY_CAPABILITIES,
    PROCESS_INFORMATION, ResumeThread, STARTF_USESTDHANDLES, STARTUPINFOEXW, TerminateProcess,
    UpdateProcThreadAttribute, WaitForSingleObject,
};

use crate::{Output, Ran, Reach};

mod written;

use written::commands_write;

/// The capability of a container that reaches the internet ("internetClient").
const INTERNET: &str = "S-1-15-3-1";

/// A capability granted (`SE_GROUP_ENABLED`).
const ENABLED: u32 = 4;

/// What every app is (`ALL APPLICATION PACKAGES`).
const EVERY_APP: &str = "S-1-15-2-1";

/// The capability of Cardwave's own that program folders let in.
const PROGRAMS: &str = "cardwavePrograms";

/// The most a folder of programs is copied at.
const COPY_LIMIT: u64 = 512 << 20;

/// The file of a copied folder that says what it was copied from.
const STAMP: &str = ".cardwave-copy";

/// An entry that lets a SID in (`ACCESS_ALLOWED_ACE_TYPE`).
const ALLOWED: u8 = 0;

/// What the AppContainer profile of a folder is called, before its hash.
const CONTAINER: &str = "Cardwave.Shell.";

/// How often a command that runs is asked whether it has ended or is stopped.
const LOOK: u32 = 100;

/// The most memory a command's processes take together.
const MEMORY_LIMIT: usize = 1 << 30;

/// The variables a command is given, of the server's own where it has them;
/// without `LOCALAPPDATA` Windows makes no process in a container (error 203).
const KEPT: [&str; 7] = [
    "SystemRoot",
    "windir",
    "ComSpec",
    "PATHEXT",
    "SystemDrive",
    "NUMBER_OF_PROCESSORS",
    "LOCALAPPDATA",
];

fn wide(text: impl AsRef<OsStr>) -> Vec<u16> {
    text.as_ref().encode_wide().chain([0]).collect()
}

/// A capability's SID, made of its text, freed on drop.
struct Capability(PSID);

impl Capability {
    fn of(text: &str) -> anyhow::Result<Self> {
        let text = wide(text);
        let mut sid: PSID = null_mut();
        // SAFETY: the text ends in zero, and `sid` is written by the call.
        let made = unsafe { ConvertStringSidToSidW(text.as_ptr(), &mut sid) };
        ensure!(made != 0, "the sandbox's capability cannot be granted");
        Ok(Self(sid))
    }

    /// [`PROGRAMS`].
    fn programs() -> anyhow::Result<Self> {
        static TEXT: OnceLock<String> = OnceLock::new();
        if let Some(text) = TEXT.get() {
            return Self::of(text);
        }
        let name = wide(PROGRAMS);
        let (mut groups, mut sids): (*mut PSID, *mut PSID) = (null_mut(), null_mut());
        let (mut group_count, mut count) = (0u32, 0u32);
        // SAFETY: the name ends in zero; the SIDs and lists the call hands
        // back are freed with `LocalFree`, as it says, and read only before.
        let text = unsafe {
            let made = DeriveCapabilitySidsFromName(
                name.as_ptr(),
                &mut groups,
                &mut group_count,
                &mut sids,
                &mut count,
            );
            ensure!(made != 0, "the sandbox's programs cannot be granted");
            let mut text: *mut u16 = null_mut();
            let read = count > 0 && ConvertSidToStringSidW(*sids, &mut text) != 0;
            for at in 0..group_count as usize {
                LocalFree(*groups.add(at));
            }
            for at in 0..count as usize {
                LocalFree(*sids.add(at));
            }
            LocalFree(groups.cast());
            LocalFree(sids.cast());
            ensure!(read, "the sandbox's programs cannot be named");
            let length = (0..).take_while(|&at| *text.add(at) != 0).count();
            let said = String::from_utf16_lossy(std::slice::from_raw_parts(text, length));
            LocalFree(text.cast());
            said
        };
        Self::of(TEXT.get_or_init(|| text))
    }
}

impl Drop for Capability {
    fn drop(&mut self) {
        // SAFETY: the SID came from `ConvertStringSidToSidW`, which says to free it so.
        unsafe { LocalFree(self.0) };
    }
}

/// The container's SID, freed on drop.
struct Sid(PSID);

impl Drop for Sid {
    fn drop(&mut self) {
        // SAFETY: the SID came from the container's functions, which say to free it so.
        unsafe { FreeSid(self.0) };
    }
}

/// What the container of `folder` is called.
fn container_name(folder: &Path) -> anyhow::Result<Vec<u16>> {
    let real = std::fs::canonicalize(folder).context("the folder is not there")?;
    Ok(container_of(&real))
}

/// [`container_name`] of a real path, which is not followed further. A root's
/// text ends in `\` or not, as it was come by: one name.
fn container_of(real: &Path) -> Vec<u16> {
    use sha2::{Digest, Sha256};
    let real = real.to_string_lossy().to_lowercase();
    let hash = Sha256::digest(real.trim_end_matches('\\').as_bytes());
    let hash = cw_core::hex(&hash[..8]);
    wide(format!("{CONTAINER}{hash}"))
}

/// The SID Windows makes of a container's `name`, whether it is there or not.
fn sid_of(name: &[u16]) -> anyhow::Result<Sid> {
    let mut sid: PSID = null_mut();
    // SAFETY: the name ends in zero, and `sid` is written by the call.
    let found = unsafe { DeriveAppContainerSidFromAppContainerName(name.as_ptr(), &mut sid) };
    ensure!(found >= 0, "the sandbox cannot be found (0x{found:08X})");
    Ok(Sid(sid))
}

/// Whether commands ever ran in the folder at `real`, a real path (a link
/// that stands there now is not followed): its container is there.
fn has_container(real: &Path) -> anyhow::Result<bool> {
    let sid = sid_of(&container_of(real))?;
    // The SID is made of any name; only a container that is there has a folder.
    Ok(own_folder(&sid).is_ok())
}

/// The container of `folder`, made where it is not there yet.
fn container(folder: &Path) -> anyhow::Result<Sid> {
    let name = container_name(folder)?;
    let mut sid: PSID = null_mut();
    // SAFETY: the strings end in zero, and `sid` is written by the call.
    let made = unsafe {
        CreateAppContainerProfile(
            name.as_ptr(),
            name.as_ptr(),
            name.as_ptr(),
            null(),
            0,
            &mut sid,
        )
    };
    if made >= 0 {
        return Ok(Sid(sid));
    }
    ensure!(
        made == (0x8007_0000u32 | ERROR_ALREADY_EXISTS) as i32,
        "the sandbox cannot be made (0x{made:08X})"
    );
    sid_of(&name)
}

/// Lets `sid` into `folder` and all it holds with `rights`, unless it is let in already.
fn let_in(folder: &Path, sid: PSID, rights: u32) -> anyhow::Result<()> {
    let path = wide(folder);
    let mut old: *mut ACL = null_mut();
    let mut descriptor: PSECURITY_DESCRIPTOR = null_mut();
    // SAFETY: the path ends in zero; what the calls hand back is freed
    // with `LocalFree`, as they say, and read only while it lives.
    unsafe {
        let read = GetNamedSecurityInfoW(
            path.as_ptr(),
            SE_FILE_OBJECT,
            DACL_SECURITY_INFORMATION,
            null_mut(),
            null_mut(),
            &mut old,
            null_mut(),
            &mut descriptor,
        );
        ensure!(
            read == 0,
            "the folder's access cannot be read (error {read})"
        );
        let access = EXPLICIT_ACCESS_W {
            grfAccessPermissions: rights,
            grfAccessMode: GRANT_ACCESS,
            grfInheritance: SUB_CONTAINERS_AND_OBJECTS_INHERIT,
            Trustee: TRUSTEE_W {
                TrusteeForm: TRUSTEE_IS_SID,
                TrusteeType: TRUSTEE_IS_WELL_KNOWN_GROUP,
                ptstrName: sid.cast(),
                ..Default::default()
            },
        };
        let mut new: *mut ACL = null_mut();
        let merged = SetEntriesInAclW(1, &access, old, &mut new);
        let result = if merged != 0 {
            Err(anyhow::anyhow!(
                "the folder's access cannot be changed (error {merged})"
            ))
        } else if same(old, new) {
            Ok(())
        } else {
            // Windows hands the new entry down to all the folder holds.
            let set = SetNamedSecurityInfoW(
                path.as_ptr(),
                SE_FILE_OBJECT,
                DACL_SECURITY_INFORMATION,
                null_mut(),
                null_mut(),
                new,
                null(),
            );
            match set {
                0 => Ok(()),
                _ => Err(anyhow::anyhow!(
                    "the folder's access cannot be set (error {set})"
                )),
            }
        };
        LocalFree(new.cast());
        LocalFree(descriptor);
        result
    }
}

/// Whether `folder`'s access list is none, letting all in, or has an entry
/// that lets a SID in and that `is` answers yes to, given its rights and SID.
fn any_entry(folder: &Path, is: impl Fn(u32, PSID) -> bool) -> anyhow::Result<bool> {
    let path = wide(folder);
    let mut list: *mut ACL = null_mut();
    let mut descriptor: PSECURITY_DESCRIPTOR = null_mut();
    // SAFETY: the path ends in zero; the list is read only while its
    // descriptor lives, which is freed with `LocalFree`, as the call says.
    unsafe {
        let read = GetNamedSecurityInfoW(
            path.as_ptr(),
            SE_FILE_OBJECT,
            DACL_SECURITY_INFORMATION,
            null_mut(),
            null_mut(),
            &mut list,
            null_mut(),
            &mut descriptor,
        );
        ensure!(
            read == 0,
            "the folder's access cannot be read (error {read})"
        );
        let mut found = list.is_null();
        for at in 0..if found { 0 } else { (*list).AceCount as u32 } {
            let mut entry: *mut std::ffi::c_void = null_mut();
            if GetAce(list, at, &mut entry) == 0 {
                continue;
            }
            let entry = entry.cast::<ACCESS_ALLOWED_ACE>();
            if (*entry).Header.AceType != ALLOWED {
                continue;
            }
            if is((*entry).Mask, (&raw mut (*entry).SidStart).cast()) {
                found = true;
                break;
            }
        }
        LocalFree(descriptor);
        Ok(found)
    }
}

/// Whether `folder`'s access list lets every app or `sid` in.
fn lets_in(folder: &Path, sid: PSID) -> anyhow::Result<bool> {
    let every = Capability::of(EVERY_APP)?;
    // SAFETY: the SIDs are whole and live through the call.
    any_entry(folder, |_, whose| unsafe {
        EqualSid(whose, every.0) != 0 || EqualSid(whose, sid) != 0
    })
}

/// The folder of the Python a launcher's `.__target__` file names; none
/// where a command could have written the file (what it names would be open
/// to every command) or could lead either path elsewhere, or where no Python is
/// there: a project copied elsewhere no longer shows that a command wrote it.
fn runtime(file: &Path, data: &Path) -> Option<PathBuf> {
    if commands_write(file) {
        return None;
    }
    let target = PathBuf::from(std::fs::read_to_string(file).ok()?.trim());
    let folder = target.parent()?;
    let name = target.file_name()?.to_string_lossy().to_lowercase();
    let python = name.ends_with(".exe") && (name.starts_with("python") || name.starts_with("pypy"));
    let safe = python && target.is_file() && !commands_write(&target);
    (safe && crate::grantable(folder, data)).then(|| folder.to_path_buf())
}

/// A team's command's `PATH`, and the variables its programs need.
type Found = (String, Vec<(String, String)>);

/// Where a container reaches a `PATH` folder's programs, and what they need.
type Reached = (PathBuf, Vec<(String, String)>);

/// The `PATH` of a team's command, and the variables its programs need:
/// the folders of the server's `PATH` that are [`super::grantable`] and a
/// container reaches (`reached`).
fn programs(programs: &Capability, data: &Path) -> Found {
    static KNOWN: Mutex<BTreeMap<(PathBuf, PathBuf), Reached>> = Mutex::new(BTreeMap::new());
    let mut known = cw_core::lock(&KNOWN);
    let host = std::env::var_os("PATH").unwrap_or_default();
    resolve(std::env::split_paths(&host), data, &mut known, |folder| {
        crate::grantable(folder, data)
            .then(|| reached(folder, programs, data, rustup_home))
            .flatten()
    })
}

/// The `PATH` and variables of the `folders` a container reaches, each
/// looked at with `look` and kept in `known` (keyed by the data folder too,
/// a server's own) only where it is reached itself: a folder found empty is
/// looked at again each time, so a program installed while the server runs
/// is found without a restart, and one reached by a copy too, so the copy is
/// checked each time.
pub(super) fn resolve(
    folders: impl Iterator<Item = PathBuf>,
    data: &Path,
    known: &mut BTreeMap<(PathBuf, PathBuf), Reached>,
    mut look: impl FnMut(&Path) -> Option<Reached>,
) -> Found {
    let mut path = Vec::new();
    let mut needs = Vec::new();
    for folder in folders {
        let key = (folder.clone(), data.to_path_buf());
        let reach = match known.get(&key).cloned() {
            Some(reach) => Some(reach),
            None => look(&folder).inspect(|reach| {
                if reach.0 == folder {
                    known.insert(key, reach.clone());
                }
            }),
        };
        if let Some((folder, wanted)) = reach {
            path.push(folder.display().to_string());
            needs.extend(wanted);
        }
    }
    (path.join(";"), needs)
}

/// The folder of rustup's toolchains.
fn rustup_home() -> Option<PathBuf> {
    std::env::var_os("RUSTUP_HOME")
        .map(PathBuf::from)
        .or_else(|| Some(PathBuf::from(std::env::var_os("USERPROFILE")?).join(".rustup")))
}

/// Where a container reaches the programs of `folder`: there, where it
/// lets every app or [`PROGRAMS`] in or can be made to; in a copy, where
/// it is in `Program Files` and cannot (as Node.js's installer leaves
/// it); else nowhere. One a command could have written ([`commands_write`])
/// stays on its `PATH` as named, and nothing of it or for it is let in or
/// copied. Besides, what its programs need elsewhere is let in:
/// the runtimes Python's launchers name (`*.__target__`, [`runtime`]) and rustup's
/// toolchains (`rustup`), whose folder its proxies are told (`RUSTUP_HOME`),
/// where no command can have written its `rustup.exe` or that folder. Node.js
/// is told to load its modules by the paths it is given: finding their
/// real paths reads the drive's root, which no container may.
fn reached(
    folder: &Path,
    programs: &Capability,
    data: &Path,
    rustup: impl Fn() -> Option<PathBuf>,
) -> Option<Reached> {
    let read = FILE_GENERIC_READ | FILE_GENERIC_EXECUTE;
    let open = |folder: &Path| {
        crate::allowed(folder, data)
            && (lets_in(folder, programs.0).unwrap_or(false)
                || let_in(folder, programs.0, read).is_ok())
    };
    // One that is not there is not kept as written: it is looked at again.
    if !folder.is_dir() {
        return None;
    }
    let theirs = commands_write(folder);
    let place = if theirs || open(folder) {
        folder.to_path_buf()
    } else {
        if !installed(folder) {
            return None;
        }
        copied(folder, programs).ok()?
    };
    let mut needs = Vec::new();
    for entry in std::fs::read_dir(folder).into_iter().flatten().flatten() {
        let name = entry.file_name().to_string_lossy().to_lowercase();
        if !theirs
            && name.ends_with(".__target__")
            && let Some(runtime) = runtime(&entry.path(), data)
        {
            open(&runtime);
        }
        if name == "node.exe" {
            let flags = "--preserve-symlinks --preserve-symlinks-main";
            needs.push(("NODE_OPTIONS".into(), flags.into()));
        }
        if !theirs
            && name == "rustup.exe"
            && !commands_write(&entry.path())
            && let Some(home) = rustup().filter(|home| !commands_write(home) && open(home))
        {
            needs.push(("RUSTUP_HOME".into(), home.display().to_string()));
        }
    }
    Some((place, needs))
}

/// Whether `folder` is in `Program Files`, in whatever case or short form
/// it is written.
pub(super) fn installed(folder: &Path) -> bool {
    let Ok(folder) = folder.canonicalize() else {
        return false;
    };
    ["ProgramFiles", "ProgramFiles(x86)", "ProgramW6432"]
        .iter()
        .filter_map(std::env::var_os)
        .filter_map(|root| Path::new(&root).canonicalize().ok())
        .any(|root| folder.starts_with(root))
}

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

/// A copy of `folder` that [`PROGRAMS`] reaches, made anew where the
/// folder's own files or the size of its whole tree changed since (an
/// update inside a subfolder), or some of the copy's files are gone (the
/// temporary folder was cleaned), unless a command still runs from it.
/// Refused over [`COPY_LIMIT`], for a junction and for a subfolder that may
/// not be read; a refused folder is walked again only once its own files
/// change. `PATH` may spell a folder in several cases: it is one.
fn copied(folder: &Path, programs: &Capability) -> anyhow::Result<PathBuf> {
    use sha2::{Digest, Sha256};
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
    let hash = Sha256::digest(spelled.as_bytes());
    let hash = cw_core::hex(&hash[..8]);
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

/// [`copied`] with [`PROGRAMS`], for the tests.
#[cfg(test)]
pub(super) fn copied_for_test(folder: &Path) -> anyhow::Result<PathBuf> {
    copied(folder, &Capability::programs()?)
}

/// Whether [`PROGRAMS`] reaches `asked` once `folder` was looked at
/// ([`reached`]), for the tests.
#[cfg(test)]
pub(super) fn opens_for_test(folder: &Path, data: &Path, asked: &Path) -> anyhow::Result<bool> {
    let programs = Capability::programs()?;
    // Never the machine's own toolchains: `asked` is the tests' `.rustup`.
    let rustup = || Some(asked.to_path_buf()).filter(|asked| asked.ends_with(".rustup"));
    let reach = reached(folder, &programs, data, rustup);
    ensure!(reach.is_some(), "not reached");
    lets_in(asked, programs.0)
}

/// Whether two access lists are the same, byte for byte.
///
/// SAFETY: both point to a whole list or are null.
unsafe fn same(one: *const ACL, other: *const ACL) -> bool {
    if one.is_null() || other.is_null() {
        return one == other;
    }
    unsafe {
        let (a, b) = ((*one).AclSize as usize, (*other).AclSize as usize);
        a == b
            && std::slice::from_raw_parts(one.cast::<u8>(), a)
                == std::slice::from_raw_parts(other.cast::<u8>(), b)
    }
}

/// The folder Windows keeps for the container `sid`, which it may write.
fn own_folder(sid: &Sid) -> anyhow::Result<String> {
    // SAFETY: what the calls hand back is freed as they say, and read only while it lives.
    unsafe {
        let mut text: *mut u16 = null_mut();
        ensure!(
            ConvertSidToStringSidW(sid.0, &mut text) != 0,
            "the sandbox's name cannot be read"
        );
        let mut path: *mut u16 = null_mut();
        let found = GetAppContainerFolderPath(text, &mut path);
        LocalFree(text.cast());
        ensure!(found >= 0, "the sandbox has no folder (0x{found:08X})");
        let length = (0..).take_while(|&at| *path.add(at) != 0).count();
        let folder = String::from_utf16_lossy(std::slice::from_raw_parts(path, length));
        CoTaskMemFree(path.cast());
        Ok(folder)
    }
}

/// The command's environment: `KEPT` of the server's, and a `PATH` of
/// Windows' own folders, sorted as Windows wants it; with `own`, the
/// programs' `PATH` after them and their variables, and `own` for what
/// programs keep.
fn environment(own: Option<(&str, &Found)>) -> Vec<u16> {
    let root = std::env::var("SystemRoot").unwrap_or_else(|_| r"C:\Windows".into());
    let mut all: Vec<(String, String)> = KEPT
        .iter()
        .filter_map(|name| Some((name.to_string(), std::env::var(name).ok()?)))
        .collect();
    let mut path = format!(r"{root}\System32;{root};{root}\System32\WindowsPowerShell\v1.0");
    if let Some((own, (programs, needs))) = own {
        // Windows itself gives a container's process its own LOCALAPPDATA, TEMP and TMP.
        for name in ["APPDATA", "USERPROFILE", "HOME"] {
            all.push((name.into(), own.to_string()));
        }
        all.extend(needs.iter().cloned());
        path = format!("{path};{programs}");
    }
    all.push(("PATH".into(), path));
    all.sort_by_key(|(name, _)| name.to_uppercase());
    let mut block: Vec<u16> = Vec::new();
    for (name, value) in all {
        block.extend(OsStr::new(&format!("{name}={value}")).encode_wide());
        block.push(0);
    }
    block.push(0);
    block
}

/// A process attribute list, deleted on drop.
struct Attributes(Vec<u8>);

impl Attributes {
    fn new(count: u32) -> anyhow::Result<Self> {
        let mut size = 0;
        // SAFETY: the first call only says the size; the second is given that much.
        unsafe {
            InitializeProcThreadAttributeList(null_mut(), count, 0, &mut size);
            let mut list = Self(vec![0; size]);
            ensure!(
                InitializeProcThreadAttributeList(list.list(), count, 0, &mut size) != 0,
                "the sandbox's process cannot be described"
            );
            Ok(list)
        }
    }

    fn list(&mut self) -> LPPROC_THREAD_ATTRIBUTE_LIST {
        self.0.as_mut_ptr().cast()
    }

    /// SAFETY: `value` lives as long as the list is used.
    unsafe fn set<T>(&mut self, attribute: u32, value: *const T) -> anyhow::Result<()> {
        let list = self.list();
        let set = unsafe {
            UpdateProcThreadAttribute(
                list,
                0,
                attribute as usize,
                value.cast(),
                size_of::<T>(),
                null_mut(),
                null(),
            )
        };
        ensure!(set != 0, "the sandbox's process cannot be described");
        Ok(())
    }
}

impl Drop for Attributes {
    fn drop(&mut self) {
        // SAFETY: the list was initialized by `new`.
        unsafe { DeleteProcThreadAttributeList(self.list()) };
    }
}

pub fn run(
    folder: &Path,
    command: &str,
    time: Duration,
    stopped: &AtomicBool,
    reach: Reach,
) -> anyhow::Result<Ran> {
    let sid = container(folder)?;
    let_in(folder, sid.0, FILE_ALL_ACCESS)?;
    let reached = match reach.programs {
        true => {
            let capability = Capability::programs()?;
            let found = programs(&capability, &reach.data);
            Some((own_folder(&sid)?, found, capability))
        }
        false => None,
    };
    let internet = match reach.network {
        true => Some(Capability::of(INTERNET)?),
        false => None,
    };
    // All a command's token holds besides `sid`; none may be an app's own
    // (`written::is_own` rests on it).
    let mut granted: Vec<SID_AND_ATTRIBUTES> = internet
        .iter()
        .chain(reached.as_ref().map(|(_, _, capability)| capability))
        .map(|capability| SID_AND_ATTRIBUTES {
            Sid: capability.0,
            Attributes: ENABLED,
        })
        .collect();
    let (reader, writer) = std::io::pipe().context("no pipe for the command's output")?;
    let writer = OwnedHandle::from(writer);
    let out = writer.as_raw_handle() as HANDLE;
    // SAFETY: the handle is the pipe's, which lives until the process is made.
    let inherit = unsafe { SetHandleInformation(out, HANDLE_FLAG_INHERIT, HANDLE_FLAG_INHERIT) };
    ensure!(inherit != 0, "the command's output cannot be handed over");
    let environment = environment(
        reached
            .as_ref()
            .map(|(own, found, _)| (own.as_str(), found)),
    );
    let (child, thread) = spawn(folder, command, (sid.0, &mut granted), &environment, out)?;
    // The process holds its own copy; with ours closed the output ends when its do.
    drop(writer);
    let job = job(&child);
    // SAFETY: the thread is the new process's, held suspended until it is in its job.
    unsafe {
        if job.is_err() {
            TerminateProcess(child.as_raw_handle() as HANDLE, 1);
        } else {
            ResumeThread(thread.as_raw_handle() as HANDLE);
        }
    }
    Ok(wait(&child, &job?, reader, time, stopped))
}

/// Makes the process of `command` in `folder`, suspended, in the container
/// whose SID is `container`'s first with the capabilities its second
/// grants, its output and errors going to `out`: its process and its
/// thread, ours to close.
fn spawn(
    folder: &Path,
    command: &str,
    (sid, granted): (PSID, &mut [SID_AND_ATTRIBUTES]),
    environment: &[u16],
    out: HANDLE,
) -> anyhow::Result<(OwnedHandle, OwnedHandle)> {
    let mut attributes = Attributes::new(2)?;
    let capabilities = SECURITY_CAPABILITIES {
        AppContainerSid: sid,
        Capabilities: match granted.is_empty() {
            true => null_mut(),
            false => granted.as_mut_ptr(),
        },
        CapabilityCount: granted.len() as u32,
        Reserved: 0,
    };
    // Only the output's handle goes to the process, not the server's others.
    let handles = [out];
    // SAFETY: both values live until the process is made.
    unsafe {
        attributes.set(PROC_THREAD_ATTRIBUTE_SECURITY_CAPABILITIES, &capabilities)?;
        attributes.set(PROC_THREAD_ATTRIBUTE_HANDLE_LIST, &handles)?;
    }
    let mut startup: STARTUPINFOEXW = unsafe { std::mem::zeroed() };
    startup.StartupInfo.cb = size_of::<STARTUPINFOEXW>() as u32;
    startup.StartupInfo.dwFlags = STARTF_USESTDHANDLES;
    startup.StartupInfo.hStdOutput = out;
    startup.StartupInfo.hStdError = out;
    startup.lpAttributeList = attributes.list();

    let root = std::env::var("SystemRoot").unwrap_or_else(|_| r"C:\Windows".into());
    let program = wide(format!(r"{root}\System32\cmd.exe"));
    let mut line = wide(format!("cmd.exe /d /s /c \"{command}\""));
    let directory = wide(folder);
    let mut process: PROCESS_INFORMATION = unsafe { std::mem::zeroed() };
    // SAFETY: every string ends in zero and lives through the call; the
    // command line is a buffer of its own, as the call may write to it.
    let made = unsafe {
        CreateProcessW(
            program.as_ptr(),
            line.as_mut_ptr(),
            null(),
            null(),
            1,
            CREATE_SUSPENDED
                | CREATE_NO_WINDOW
                | CREATE_UNICODE_ENVIRONMENT
                | EXTENDED_STARTUPINFO_PRESENT,
            environment.as_ptr().cast(),
            directory.as_ptr(),
            &startup.StartupInfo,
            &mut process,
        )
    };
    if made == 0 {
        bail!(
            "the command cannot be started: {}",
            std::io::Error::last_os_error()
        );
    }
    // SAFETY: the handles are the new process's, ours to close.
    Ok(unsafe {
        (
            OwnedHandle::from_raw_handle(process.hProcess),
            OwnedHandle::from_raw_handle(process.hThread),
        )
    })
}

/// Waits for the command's process `child` for at most `time` and until
/// `stopped` is set, ends its `job` with all it left running, and reads
/// its output from `reader`.
fn wait(
    child: &OwnedHandle,
    job: &OwnedHandle,
    reader: PipeReader,
    time: Duration,
    stopped: &AtomicBool,
) -> Ran {
    let output = Output::read(reader);
    let until = Instant::now() + time;
    // SAFETY: the handles are the process's and its job's, alive here.
    let code = unsafe {
        let process = child.as_raw_handle() as HANDLE;
        let mut waited = WAIT_TIMEOUT;
        while waited == WAIT_TIMEOUT && Instant::now() < until && !stopped.load(Ordering::Relaxed) {
            waited = WaitForSingleObject(process, LOOK);
        }
        let mut code = 0;
        let ended = waited != WAIT_TIMEOUT && GetExitCodeProcess(process, &mut code) != 0;
        // What the command left running ends with it, and its output with them.
        TerminateJobObject(job.as_raw_handle() as HANDLE, 1);
        ended.then_some(code)
    };
    Ran {
        output: text(&output.take()),
        code,
        drive_refused: false,
    }
}

/// A command's output as text: UTF-8 where it is (cut at its end or not),
/// else in the OEM code page, which cmd writes a pipe in (chcp in the
/// command changes it only for the programs it starts).
fn text(output: &[u8]) -> String {
    match std::str::from_utf8(output) {
        Ok(text) => text.to_string(),
        Err(cut) if cut.error_len().is_none() => String::from_utf8_lossy(output).into_owned(),
        Err(_) => {
            let length = i32::try_from(output.len()).unwrap_or(i32::MAX);
            let mut wide = vec![0u16; output.len()];
            // SAFETY: both buffers live through the call, with their lengths.
            let written = unsafe {
                MultiByteToWideChar(
                    CP_OEMCP,
                    0,
                    output.as_ptr(),
                    length,
                    wide.as_mut_ptr(),
                    length,
                )
            };
            match written {
                0 => String::from_utf8_lossy(output).into_owned(),
                count => String::from_utf16_lossy(&wide[..count as usize]),
            }
        }
    }
}

/// A job that holds the process and all it starts, ends them when it is
/// closed, and keeps them to `MEMORY_LIMIT`.
fn job(child: &OwnedHandle) -> anyhow::Result<OwnedHandle> {
    // SAFETY: the calls are given a handle they made or the child's, and a
    // limit of their own type.
    unsafe {
        let handle = CreateJobObjectW(null(), null());
        ensure!(!handle.is_null(), "no job object for the command");
        let job = OwnedHandle::from_raw_handle(handle);
        let mut limit: JOBOBJECT_EXTENDED_LIMIT_INFORMATION = std::mem::zeroed();
        limit.BasicLimitInformation.LimitFlags =
            JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE | JOB_OBJECT_LIMIT_JOB_MEMORY;
        limit.JobMemoryLimit = MEMORY_LIMIT;
        let set = SetInformationJobObject(
            job.as_raw_handle() as HANDLE,
            JobObjectExtendedLimitInformation,
            (&raw const limit).cast(),
            size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>() as u32,
        );
        ensure!(set != 0, "the command's job object cannot be set");
        ensure!(
            AssignProcessToJobObject(
                job.as_raw_handle() as HANDLE,
                child.as_raw_handle() as HANDLE
            ) != 0,
            "the command cannot be put in its job object"
        );
        Ok(job)
    }
}
