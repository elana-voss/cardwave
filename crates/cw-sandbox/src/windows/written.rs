//! What a command could have written: a file or folder that then opens
//! nothing to other commands (the module's parent asks). The rule is the
//! head of [`commands_write`].

use std::ffi::{OsStr, OsString};
use std::os::windows::ffi::OsStringExt;
use std::os::windows::fs::OpenOptionsExt;
use std::os::windows::io::AsRawHandle;
use std::path::{Component, Path, PathBuf, Prefix};

use windows_sys::Win32::Foundation::HANDLE;
use windows_sys::Win32::Security::PSID;
use windows_sys::Win32::Storage::FileSystem::{
    FILE_FLAG_BACKUP_SEMANTICS, FILE_FLAG_OPEN_REPARSE_POINT, GetFinalPathNameByHandleW,
    QueryDosDeviceW,
};

use super::acl::any_entry;
use super::{CONTAINER, Sid, has_container, sid_of, wide};

/// The rights to change a file or folder, or who may: write and append data,
/// delete what a folder holds, delete, change the access list or the owner,
/// and all or writing as a whole (`GENERIC_ALL`, `GENERIC_WRITE`).
const CHANGES: u32 = 0x2 | 0x4 | 0x40 | 0x1_0000 | 0x4_0000 | 0x8_0000 | 0x1000_0000 | 0x4000_0000;

/// Whether a command could have written `path` (a file or a folder) or where
/// it leads: some link on its way, of a folder or the file itself, stands
/// where commands write, or its end does; where it has no end, yes.
///
/// A name is never judged, it has many spellings (a drive letter for a
/// folder, short names); only real paths are, as the system gives them for an
/// open handle. Bound: the attacker is a command in its container. A share of
/// the project on this same computer (its network path, a drive mapped to it)
/// named on `PATH` is a person's setup and outside of it.
pub(super) fn commands_write(path: &Path) -> bool {
    // More links than these, and the system follows them no further either.
    const LINKS: usize = 63;
    let Ok(end) = path.canonicalize() else {
        return true;
    };
    let mut path = path.to_path_buf();
    for _ in 0..=LINKS {
        let Ok(way) = std::path::absolute(&path) else {
            return true;
        };
        match past_drive(&way) {
            Err(()) => return true,
            Ok(Some(real)) => {
                path = real;
                continue;
            }
            Ok(None) => {}
        }
        // The outermost, as the system follows them. A part that cannot be
        // looked at may be a link a command hid.
        let mut link = None;
        for part in way.ancestors() {
            match part.symlink_metadata() {
                Ok(is) if is.is_symlink() => link = Some(part),
                Ok(_) => {}
                Err(_) => return true,
            }
        }
        let Some(link) = link else {
            return written(&end);
        };
        let (Ok(to), Ok(place), Ok(rest)) = (link.read_link(), place(link), way.strip_prefix(link))
        else {
            return true;
        };
        let Some(folder) = place.parent().filter(|_| !written(&place)) else {
            return true;
        };
        // Joined, an empty rest would leave a `\` at a file's end.
        path = folder.join(to);
        path.extend(rest);
    }
    true
}

/// The real path of `link` itself, not of what it leads to.
fn place(link: &Path) -> std::io::Result<PathBuf> {
    let handle = std::fs::OpenOptions::new()
        .access_mode(0)
        .custom_flags(FILE_FLAG_BACKUP_SEMANTICS | FILE_FLAG_OPEN_REPARSE_POINT)
        .open(link)?;
    let mut path = vec![0u16; 0x8000];
    // SAFETY: the handle is open and the buffer lives through the call, with its length.
    let length = unsafe {
        let handle = handle.as_raw_handle() as HANDLE;
        GetFinalPathNameByHandleW(handle, path.as_mut_ptr(), path.len() as u32, 0)
    };
    match path.get(..length as usize) {
        Some(path) if !path.is_empty() => Ok(OsString::from_wide(path).into()),
        _ => Err(std::io::Error::last_os_error()),
    }
}

/// `way` by the folder its drive letter stands for (`subst`), whose path may
/// pass links of its own; none where the letter is a drive. An error where
/// the system does not say, and for a way that names no drive or share.
fn past_drive(way: &Path) -> Result<Option<PathBuf>, ()> {
    let mut parts = way.components();
    let Some(Component::Prefix(prefix)) = parts.next() else {
        return Err(());
    };
    let letter = match prefix.kind() {
        Prefix::Disk(letter) | Prefix::VerbatimDisk(letter) => char::from(letter),
        Prefix::UNC(..) | Prefix::VerbatimUNC(..) => return Ok(None),
        // A drive mounted in a folder.
        Prefix::Verbatim(name) if name.to_string_lossy().starts_with("Volume{") => return Ok(None),
        _ => return Err(()),
    };
    let device = wide(format!("{letter}:"));
    let mut target = vec![0u16; 0x8000];
    // SAFETY: the name ends in zero, and the buffer lives through the call, with its length.
    let length =
        unsafe { QueryDosDeviceW(device.as_ptr(), target.as_mut_ptr(), target.len() as u32) };
    if length == 0 {
        return Err(());
    }
    let target = target.split(|&unit| unit == 0).next().unwrap_or_default();
    let target = String::from_utf16(target).map_err(drop)?;
    Ok(drive_folder(&target)?.map(|folder| {
        let mut real = PathBuf::from(format!(r"\\?\{folder}"));
        real.extend(parts.filter(|part| *part != Component::RootDir));
        real
    }))
}

/// The folder a drive letter that is `target` to the system stands for; none
/// for a drive of its own or the network's (`;` before the letter). An error
/// for a folder on a device, whose links on the way would not be seen.
fn drive_folder(target: &str) -> Result<Option<&str>, ()> {
    if let Some(folder) = target.strip_prefix(r"\??\") {
        return Ok(Some(folder));
    }
    let device = target.strip_prefix(r"\Device\").ok_or(())?;
    match device.split_once('\\') {
        Some((_, rest)) if !rest.starts_with(';') => Err(()),
        _ => Ok(None),
    }
}

/// Whether a command could have written what is at `real`, a real path: it or
/// a folder above it is some container's commands' folder, is a container's
/// own (Windows' `Packages`), or lets a container (any app's SID) change it, but
/// for the app whose own folder in `Packages` it is in ([`is_own`]).
/// The access lists alone do not say it, as a command may take its own entry
/// out of them; where they cannot be read, yes, but for [`stores_folder`].
fn written(real: &Path) -> bool {
    let package = package(real);
    // For what is in the app's folder.
    let own = package
        .as_ref()
        .and_then(|(folder, name)| Some((folder, sid_of(&wide(name)).ok()?)));
    let changes = |path: &Path| {
        let own = own.as_ref().filter(|(folder, _)| path.starts_with(folder));
        any_entry(path, |rights, whose| {
            // SAFETY: a SID is at least 8 bytes, its third to eighth the
            // authority, which is 15 for every app, container and capability.
            let authority = unsafe { *whose.cast::<[u8; 8]>() };
            authority[2..] == [0, 0, 0, 0, 0, 15]
                && rights & CHANGES != 0
                && !own.is_some_and(|(_, sid)| is_own(whose, sid))
        })
        .unwrap_or_else(|_| !stores_folder(path))
    };
    package.as_ref().is_some_and(|(_, name)| commands(name))
        || real
            .ancestors()
            .any(|part| has_container(part).unwrap_or(true) || changes(part))
}

/// Whether `real`, a real path, is the folder Windows keeps the Store's apps
/// in: a user may not read its access list, and no command may write there.
fn stores_folder(real: &Path) -> bool {
    std::env::var_os("ProgramFiles")
        .and_then(|root| Path::new(&root).canonicalize().ok())
        .is_some_and(|root| real == root.join("WindowsApps"))
}

/// The folder Windows keeps for an app's container (in `Packages`) that
/// `real` is in, or is, and that container's name.
fn package(real: &Path) -> Option<(PathBuf, OsString)> {
    let local = std::env::var_os("LOCALAPPDATA")?;
    let packages = Path::new(&local).join("Packages").canonicalize().ok()?;
    let inside = real.strip_prefix(&packages).ok()?;
    let name = inside.components().next()?.as_os_str();
    Some((packages.join(name), name.to_owned()))
}

/// Whether `name` is of a container of commands.
fn commands(name: &OsStr) -> bool {
    let name = name.to_string_lossy().to_lowercase();
    name.starts_with(&CONTAINER.to_lowercase())
}

/// Whether `whose` is the app's own `sid`, as its container (`S-1-15-2-`) or
/// as the capability (`S-1-15-3-`) of the same seven numbers. No command's
/// token holds either: its container is Cardwave's own, its capabilities are
/// the parent's `granted` (`run`), [`super::INTERNET`] and [`super::PROGRAMS`].
fn is_own(whose: PSID, sid: &Sid) -> bool {
    /// How long a SID of 8 numbers is, its head of 8 bytes first.
    const LENGTH: usize = 8 + 8 * 4;
    // SAFETY: both SIDs are whole: as long as the count in the second byte says.
    unsafe {
        if *whose.cast::<u8>().add(1) != 8 || *sid.0.cast::<u8>().add(1) != 8 {
            return false;
        }
        let mut whose = *whose.cast::<[u8; LENGTH]>();
        // The first number, little-endian: a capability's 3 for a container's 2.
        if whose[8..12] == [3, 0, 0, 0] {
            whose[8] = 2;
        }
        whose == *sid.0.cast::<[u8; LENGTH]>()
    }
}

#[cfg(test)]
mod tests {
    use super::super::acl::{EVERY_APP, let_in};
    use super::super::{CONTAINER, Capability, INTERNET, container_of};
    use super::super::{sid_of, wide};
    use super::{drive_folder, stores_folder, written};
    use std::path::Path;
    use windows_sys::Win32::Security::Authorization::ConvertSidToStringSidW;
    use windows_sys::Win32::Security::PSID;
    use windows_sys::Win32::Storage::FileSystem::FILE_ALL_ACCESS;

    /// The SID of the app `name` as a capability.
    fn capability(name: &str) -> Capability {
        let sid = sid_of(&wide(name)).unwrap();
        let mut text: *mut u16 = std::ptr::null_mut();
        // SAFETY: the SID is whole; the text is read while it lives, to its zero.
        let said = unsafe {
            assert!(ConvertSidToStringSidW(sid.0, &mut text) != 0);
            let length = (0..).take_while(|&at| *text.add(at) != 0).count();
            let said = String::from_utf16_lossy(std::slice::from_raw_parts(text, length));
            windows_sys::Win32::Foundation::LocalFree(text.cast());
            said
        };
        Capability::of(&said.replacen("S-1-15-2-", "S-1-15-3-", 1)).unwrap()
    }

    /// An app's own folder is its own to change, in both forms of its SID, so
    /// a Store Python's Scripts folder is not a command's; no other app's is,
    /// nor one named as a commands' container.
    #[test]
    fn an_apps_own_folder_is_not_a_commands() {
        let name = format!("CardwaveTest.{}", std::process::id());
        let other = format!("{name}.other");
        let theirs = format!("{CONTAINER}test{}", std::process::id());
        let local = std::env::var_os("LOCALAPPDATA").unwrap();
        let packages = Path::new(&local).join("Packages");
        let of = |app: &str, part: &str, more: Option<PSID>| {
            let folder = packages.join(app).join(part);
            std::fs::create_dir_all(&folder).unwrap();
            let sids = (sid_of(&wide(app)).unwrap(), capability(app));
            for sid in [sids.0.0, sids.1.0].into_iter().chain(more) {
                let_in(&folder, sid, FILE_ALL_ACCESS).unwrap();
            }
            written(&folder.canonicalize().unwrap())
        };
        let (sid, as_capability) = (sid_of(&wide(&other)).unwrap(), capability(&other));
        let every = Capability::of(EVERY_APP).unwrap();
        let are = [
            of(&name, "own", None),
            of(&name, "other", Some(sid.0)),
            of(&name, "capability", Some(as_capability.0)),
            of(&name, "every", Some(every.0)),
            of(&theirs, "own", None),
        ];
        for app in [&name, &theirs] {
            std::fs::remove_dir_all(packages.join(app)).unwrap();
        }
        assert_eq!(are, [false, true, true, true, true]);
    }

    /// What a command is granted is in neither form of an app's own SID.
    #[test]
    fn no_capability_of_a_command_is_an_apps_own() {
        let [internet, programs] = [Capability::of(INTERNET), Capability::programs()];
        for sid in [internet.unwrap(), programs.unwrap()] {
            // SAFETY: a SID's second byte is how many numbers it has; an app's has 8.
            assert_ne!(unsafe { *sid.0.cast::<[u8; 8]>() }[1], 8);
        }
    }

    /// A share's or mounted volume's root has one container, spelled with
    /// the slash a path's ancestors give it or without, as a handle does.
    #[test]
    fn a_root_has_one_container_with_its_slash_or_without() {
        let of = |path| container_of(Path::new(path));
        assert_eq!(of(r"\\?\UNC\server\share\"), of(r"\\?\UNC\server\share"));
    }

    /// Only the Store's own folder may be unreadable; one beside or in it is judged.
    #[test]
    fn only_the_stores_folder_may_be_unreadable() {
        let root = std::env::var_os("ProgramFiles").unwrap();
        let root = Path::new(&root).canonicalize().unwrap();
        let parts = [
            "WindowsApps",
            "WindowsAppsX",
            "WindowsApps/app",
            "",
            "sub/WindowsApps",
        ];
        let is = parts.map(|part| stores_folder(&root.join(part)));
        assert_eq!(is, [true, false, false, false, false]);
    }

    /// A letter on a folder of a device is no drive; a disk's, a mapped one's is.
    #[test]
    fn only_a_drive_of_its_own_is_one() {
        for (target, is) in [
            (r"\??\C:\project", Ok(Some(r"C:\project"))),
            (r"\Device\HarddiskVolume3", Ok(None)),
            (r"\Device\LanmanRedirector\;Z:01\server\share", Ok(None)),
            (r"\Device\HarddiskVolume3\project", Err(())),
            (r"\GLOBAL??\C:\project", Err(())),
        ] {
            assert_eq!(drive_folder(target), is, "{target}");
        }
    }
}
