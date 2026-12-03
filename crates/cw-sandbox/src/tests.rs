//! The sandbox's own tests, on Windows only.

use crate::OUTPUT_LIMIT;
use crate::keep;
use crate::reads_drive;
use crate::windows::{copied_for_test as copied, installed, opens_for_test as opens, resolve};
use std::cell::Cell;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::sync::atomic::AtomicBool;
use std::time::Duration;

/// cmd runs only the first line of a command; one of several lines is
/// refused, not told as that line's success.
#[test]
fn a_command_of_several_lines_is_refused() {
    let folder = std::env::temp_dir().join(format!("cardwave-lines-{}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    let ran = crate::run(
        &folder,
        "echo one\r\necho two",
        Duration::from_secs(20),
        &AtomicBool::new(false),
    );
    let _ = std::fs::remove_dir_all(&folder);
    let failure = ran.map(|ran| ran.output).unwrap_err().to_string();
    assert!(failure.contains("&&"), "{failure}");
}

/// What cmd writes that is not ASCII (a file's name with an umlaut, its
/// own messages on a Windows not in English) reaches the model whole.
#[test]
fn a_commands_output_keeps_letters_that_are_not_ascii() {
    let folder = std::env::temp_dir().join(format!("cardwave-letters-{}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    let ran = crate::run(
        &folder,
        "echo Straße üä",
        Duration::from_secs(20),
        &AtomicBool::new(false),
    );
    let _ = std::fs::remove_dir_all(&folder);
    let ran = ran.unwrap();
    assert_eq!((ran.code, ran.output.trim()), (Some(0), "Straße üä"));
}

/// A command that prints far more than is used is read to its end, and
/// only its first `OUTPUT_LIMIT` bytes are held meanwhile.
#[test]
fn a_commands_output_is_held_only_up_to_its_limit_while_it_is_read() {
    use std::io::Read;
    let kept = Mutex::new(Vec::new());
    let mut printed = std::io::repeat(b'x').take(64 * OUTPUT_LIMIT as u64);
    keep(&mut printed, &kept);
    assert_eq!(printed.limit(), 0, "read to its end");
    assert_eq!(kept.into_inner().unwrap().len(), OUTPUT_LIMIT);
}

/// A `PATH` folder found empty is not remembered: it is looked at again, so
/// a program installed into it while the server runs is found without a
/// restart; a folder found with programs is remembered and not looked at anew.
#[test]
fn a_path_folder_found_empty_is_not_remembered() {
    let data = Path::new(r"C:\data");
    let mut known = BTreeMap::new();
    let empty = PathBuf::from(r"C:\empty");
    let full = PathBuf::from(r"C:\full");
    let has_tool = Cell::new(false);
    let full_looks = Cell::new(0);
    let mut look = |folder: &Path| -> Option<(PathBuf, Vec<(String, String)>)> {
        if folder == full {
            full_looks.set(full_looks.get() + 1);
            return Some((folder.to_path_buf(), Vec::new()));
        }
        (folder == empty && has_tool.get()).then(|| (folder.to_path_buf(), Vec::new()))
    };
    let folders = || [empty.clone(), full.clone()].into_iter();

    // The empty folder holds no programs: not in the PATH, and not remembered.
    let (path, _) = resolve(folders(), data, &mut known, &mut look);
    assert_eq!(path, full.display().to_string());

    // A program installed into it is found at once, without a restart.
    has_tool.set(true);
    let (path, _) = resolve(folders(), data, &mut known, &mut look);
    assert_eq!(path, format!("{};{}", empty.display(), full.display()));

    // The full folder was looked at once only: it was remembered.
    assert_eq!(full_looks.get(), 1);
}

/// A program updated inside a subfolder of its folder is copied anew,
/// though the folder's own files are as they were.
#[test]
fn a_folder_of_programs_is_copied_anew_when_its_tree_changes() {
    let folder = std::env::temp_dir().join(format!("cardwave-copy-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(folder.join("lib")).unwrap();
    std::fs::write(folder.join("tool.exe"), "").unwrap();
    std::fs::write(folder.join("lib/part.js"), "one").unwrap();
    let copy = copied(&folder).unwrap();
    std::fs::write(folder.join("lib/part.js"), "one, two").unwrap();
    assert_eq!(copied(&folder).unwrap(), copy);
    let part = std::fs::read_to_string(copy.join("lib/part.js")).unwrap();
    let _ = std::fs::remove_dir_all(&folder);
    let _ = std::fs::remove_dir_all(&copy);
    assert_eq!(part, "one, two");
}

/// `dir` and `vol` are read as commands only where one stands, not in an
/// option, a path or a text.
#[test]
fn only_a_command_dir_or_vol_reads_the_drive() {
    for command in [
        "dir",
        " DIR /b",
        "dir/b src",
        "cd src && dir>out.txt",
        "cd src&@vol c:",
        "echo a | dir",
        "(dir)",
        "echo \"a\" & vol",
    ] {
        assert!(reads_drive(command), "{command}");
    }
    for command in [
        "cargo build --target-dir out",
        "git --git-dir=.git status",
        "cd dir && python a.py",
        "cd src\\dir",
        "dir\\tool.exe",
        "dir-sync",
        "echo \"a & dir b\"",
        "directory",
    ] {
        assert!(!reads_drive(command), "{command}");
    }
}

/// A folder reached by a copy is looked at at every command, so its copy is
/// checked again while the server runs.
#[test]
fn a_copied_folder_is_looked_at_again() {
    let mut known = BTreeMap::new();
    let looks = Cell::new(0);
    for _ in 0..2 {
        let folders = [PathBuf::from(r"C:\tool")].into_iter();
        let (path, _) = resolve(folders, Path::new(r"C:\data"), &mut known, |_| {
            looks.set(looks.get() + 1);
            Some((PathBuf::from(r"C:\copy"), Vec::new()))
        });
        assert_eq!(path, r"C:\copy");
    }
    assert_eq!(looks.get(), 2);
}

/// A copy some of whose files were cleaned away, its stamp left, is made anew.
#[test]
fn a_copy_cleaned_in_part_is_made_anew() {
    let folder = std::env::temp_dir().join(format!("cardwave-cleaned-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(folder.join("lib")).unwrap();
    std::fs::write(folder.join("tool.exe"), "tool").unwrap();
    std::fs::write(folder.join("lib/part.js"), "one").unwrap();
    let copy = copied(&folder).unwrap();
    std::fs::remove_file(copy.join("lib/part.js")).unwrap();
    assert_eq!(copied(&folder).unwrap(), copy);
    let part = std::fs::read_to_string(copy.join("lib/part.js"));
    let _ = std::fs::remove_dir_all(&folder);
    let _ = std::fs::remove_dir_all(&copy);
    assert_eq!(part.unwrap(), "one");
}

/// A folder that cannot be copied (it holds a junction) is not walked again
/// until its own files change.
#[test]
fn a_folder_that_cannot_be_copied_is_remembered() {
    let folder = std::env::temp_dir().join(format!("cardwave-junction-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    let link = folder.join(r"lib\deep\link");
    std::fs::create_dir_all(folder.join(r"lib\deep")).unwrap();
    std::fs::create_dir_all(folder.join("other")).unwrap();
    std::fs::write(folder.join("tool.exe"), "").unwrap();
    let made = std::process::Command::new("cmd")
        .args(["/c", "mklink", "/J"])
        .args([&link, &folder.join("other")])
        .output()
        .unwrap();
    assert!(made.status.success());
    assert!(copied(&folder).is_err());
    // Deep in the tree, so the folder's own entries stay as they were.
    std::fs::remove_dir(&link).unwrap();
    let again = copied(&folder);
    std::fs::write(folder.join("more.exe"), "new").unwrap();
    let changed = copied(&folder);
    let _ = std::fs::remove_dir_all(&folder);
    for copy in [&again, &changed].into_iter().flatten() {
        let _ = std::fs::remove_dir_all(copy);
    }
    assert!(again.is_err(), "walked again");
    assert!(changed.is_ok());
}

/// A folder of `Program Files` counts as installed whatever the case `PATH`
/// writes it in.
#[test]
fn a_program_folder_is_installed_in_any_case() {
    let root = PathBuf::from(std::env::var("ProgramFiles").unwrap());
    let written = root.join("Common Files").display().to_string();
    assert!(installed(Path::new(&written.to_lowercase())));
    assert!(installed(Path::new(&written)));
    assert!(!installed(&std::env::temp_dir()));
}

/// A `.__target__` file opens the runtime it names only where no command can
/// write it: not in a commands' folder, not even after a command took the
/// folder's own entry out of its access list.
#[test]
fn a_target_file_a_command_can_write_opens_nothing() {
    let root = std::env::temp_dir().join(format!("cardwave-target-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    let [data, bin, launchers, runtime, private, program] = [
        "data",
        r"project\bin",
        "launchers",
        "runtime",
        "private",
        r"programs\open",
    ]
    .map(|name| root.join(name));
    for folder in [&data, &bin, &launchers, &runtime, &private, &program] {
        std::fs::create_dir_all(folder).unwrap();
        std::fs::write(folder.join("python.exe"), "").unwrap();
    }
    let target = |folder: &Path| folder.join("python.exe").display().to_string();
    let ran = crate::run(
        &root.join("project"),
        &format!("echo {}>bin\\x.__target__", target(&private)),
        Duration::from_secs(20),
        &AtomicBool::new(false),
    )
    .unwrap();
    std::fs::write(launchers.join("python.exe.__target__"), target(&runtime)).unwrap();
    // A name with no program behind it opens nothing either.
    std::fs::write(
        program.join("a.exe.__target__"),
        private.join("a.exe").display().to_string(),
    )
    .unwrap();
    let written = opens(&bin, &data, &private);
    let nothing = opens(&program, &data, &private);
    let reset = std::process::Command::new("icacls")
        .arg(root.join("project"))
        .args(["/reset", "/t"])
        .output()
        .unwrap();
    let stripped = opens(&bin, &data, &private);
    let legitimate = opens(&launchers, &data, &runtime);
    let _ = std::fs::remove_dir_all(&root);
    assert_eq!(ran.code, Some(0), "{}", ran.output);
    assert!(reset.status.success());
    assert!(!written.unwrap(), "opened by a command's file");
    assert!(!nothing.unwrap(), "opened without a program");
    assert!(!stripped.unwrap(), "opened by a stripped folder's file");
    assert!(legitimate.unwrap(), "the runtime is closed");
}

/// Two spellings of one folder share its copy, which is not made anew.
#[test]
fn a_folder_spelled_in_another_case_is_not_copied_anew() {
    let folder = std::env::temp_dir().join(format!("cardwave-spelled-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(folder.join("tool.exe"), "tool").unwrap();
    let copy = copied(&folder).unwrap();
    // As long as the tool, so the copy still counts as whole.
    std::fs::write(copy.join("tool.exe"), "kept").unwrap();
    let other = copied(&folder.with_file_name(upper(&folder)));
    let held = std::fs::read_to_string(copy.join("tool.exe"));
    let _ = std::fs::remove_dir_all(&folder);
    let _ = std::fs::remove_dir_all(&copy);
    assert_eq!(other.unwrap(), copy);
    assert_eq!(held.unwrap(), "kept", "copied anew");
}

/// An administrator's Git Bash (MSYS) hands its children SeBackupPrivilege, with
/// which a directory read passes an icacls deny. Taken from this process, a deny
/// binds it as it binds any user's. Only these two are disabled; a process that
/// lacks them is fine.
fn without_backup_rights() {
    use windows_sys::Win32::Foundation::{CloseHandle, HANDLE};
    use windows_sys::Win32::Security::{
        AdjustTokenPrivileges, LookupPrivilegeValueW, TOKEN_ADJUST_PRIVILEGES, TOKEN_PRIVILEGES,
    };
    use windows_sys::Win32::System::Threading::{GetCurrentProcess, OpenProcessToken};
    let mut token: HANDLE = std::ptr::null_mut();
    // SAFETY: plain Win32 calls on this process's own token, closed below; each
    // buffer outlives its call. ERROR_NOT_ALL_ASSIGNED (a privilege not held) is no failure.
    unsafe {
        if OpenProcessToken(GetCurrentProcess(), TOKEN_ADJUST_PRIVILEGES, &mut token) == 0 {
            panic!("the process's token: {}", std::io::Error::last_os_error());
        }
        for name in ["SeBackupPrivilege", "SeRestorePrivilege"] {
            let wide: Vec<u16> = name.encode_utf16().chain(Some(0)).collect();
            let mut privileges: TOKEN_PRIVILEGES = std::mem::zeroed();
            privileges.PrivilegeCount = 1;
            privileges.Privileges[0].Attributes = 0; // SE_PRIVILEGE_DISABLED
            if LookupPrivilegeValueW(
                std::ptr::null(),
                wide.as_ptr(),
                &mut privileges.Privileges[0].Luid,
            ) == 0
            {
                panic!("{name}: {}", std::io::Error::last_os_error());
            }
            let done = AdjustTokenPrivileges(
                token,
                0,
                &privileges,
                0,
                std::ptr::null_mut(),
                std::ptr::null_mut(),
            );
            assert!(done != 0, "{name}: {}", std::io::Error::last_os_error());
        }
        CloseHandle(token);
    }
}

fn upper(folder: &Path) -> String {
    let name = folder.file_name().unwrap();
    name.to_string_lossy().to_uppercase()
}

/// A folder with a subfolder the server may not read is not walked again
/// until its own files change, however it is spelled.
#[test]
fn a_folder_that_may_not_be_read_is_remembered() {
    without_backup_rights();
    let folder = std::env::temp_dir().join(format!("cardwave-denied-{}", std::process::id()));
    let deep = folder.join(r"lib\deep");
    let icacls = |rest: [&str; 2]| {
        let done = std::process::Command::new("icacls")
            .arg(&deep)
            .args(rest)
            .output()
            .unwrap();
        assert!(done.status.success());
    };
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(&deep).unwrap();
    std::fs::write(folder.join("tool.exe"), "").unwrap();
    icacls(["/deny", "*S-1-1-0:(RD)"]);
    let denied = copied(&folder);
    icacls(["/remove:d", "*S-1-1-0"]);
    let again = copied(&folder);
    let spelled = copied(&folder.with_file_name(upper(&folder)));
    std::fs::write(folder.join("more.exe"), "new").unwrap();
    let changed = copied(&folder);
    let _ = std::fs::remove_dir_all(&folder);
    for copy in [&denied, &again, &spelled, &changed].into_iter().flatten() {
        let _ = std::fs::remove_dir_all(copy);
    }
    assert!(denied.is_err(), "the subfolder was read");
    assert!(again.is_err(), "walked again");
    assert!(spelled.is_err(), "walked again in another spelling");
    assert!(changed.is_ok());
}

/// A `.__target__` file opens only a Python's folder, none of another
/// program, whoever wrote the file.
#[test]
fn a_target_file_opens_only_a_pythons_folder() {
    let root = std::env::temp_dir().join(format!("cardwave-python-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    let data = root.join("data");
    std::fs::create_dir_all(&data).unwrap();
    let names = [
        ("tool.exe", false),
        ("python.cmd", false),
        ("mypython.exe", false),
        ("pythonw.exe", true),
        ("Python3.13t.EXE", true),
        ("pypy3.exe", true),
    ];
    let opened = names.map(|(name, _)| {
        let [bin, folder] = ["bin", "folder"].map(|part| root.join(name).join(part));
        for folder in [&bin, &folder] {
            std::fs::create_dir_all(folder).unwrap();
            std::fs::write(folder.join(name), "").unwrap();
        }
        let target = folder.join(name).display().to_string();
        std::fs::write(bin.join("x.exe.__target__"), target).unwrap();
        (name, opens(&bin, &data, &folder).unwrap())
    });
    let _ = std::fs::remove_dir_all(&root);
    assert_eq!(opened, names);
}

/// A `rustup.exe` opens rustup's toolchains only where no command can have
/// written it.
#[test]
fn a_rustup_a_command_wrote_opens_nothing() {
    let root = std::env::temp_dir().join(format!("cardwave-rustup-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    let folders = [
        "data",
        r"project\bin",
        "cargo",
        r"one\.rustup",
        r"two\.rustup",
    ];
    let [data, bin, cargo, private, toolchains] = folders.map(|name| root.join(name));
    for folder in [&data, &bin, &cargo, &private, &toolchains] {
        std::fs::create_dir_all(folder).unwrap();
    }
    let ran = crate::run(
        &root.join("project"),
        "echo x>bin\\rustup.exe",
        Duration::from_secs(20),
        &AtomicBool::new(false),
    )
    .unwrap();
    std::fs::write(cargo.join("rustup.exe"), "").unwrap();
    let written = opens(&bin, &data, &private);
    let legitimate = opens(&cargo, &data, &toolchains);
    let theirs = root.join(r"project\.rustup");
    std::fs::create_dir_all(&theirs).unwrap();
    let led = opens(&cargo, &data, &theirs);
    let _ = std::fs::remove_dir_all(&root);
    assert_eq!(ran.code, Some(0), "{}", ran.output);
    assert!(!written.unwrap(), "opened by a command's file");
    assert!(legitimate.unwrap(), "the toolchains are closed");
    assert!(!led.unwrap(), "a commands' folder of toolchains is open");
}

/// Neither does one, or a `.__target__` file, reached by a link: a `PATH`
/// folder that leads into a commands' folder, a file that leads there, nor
/// one that leads out of there; a link no command made goes on.
#[test]
fn a_link_past_a_commands_folder_opens_nothing() {
    use std::os::windows::fs::symlink_file;
    let root = std::env::temp_dir().join(format!("cardwave-links-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    let at = |name: &str| root.join(name);
    let folder = |name: &str| {
        std::fs::create_dir_all(at(name)).unwrap();
        at(name)
    };
    let junction = |link: &str, to: &str| {
        let made = std::process::Command::new("cmd")
            .args(["/c", "mklink", "/J"])
            .args([at(link), at(to)])
            .output()
            .unwrap();
        assert!(made.status.success());
    };
    let data = folder("data");
    for name in [r"project\bin", r"project\out", "cargo", "files", "own"] {
        folder(name);
    }
    let ran = crate::run(
        &at("project"),
        r"echo x>bin\rustup.exe",
        Duration::from_secs(20),
        &AtomicBool::new(false),
    )
    .unwrap();
    std::fs::write(at(r"cargo\rustup.exe"), "").unwrap();
    let python = folder("python").join("python.exe");
    std::fs::write(&python, "").unwrap();
    std::fs::write(at(r"own\x.txt"), python.display().to_string()).unwrap();
    let reset = std::process::Command::new("icacls")
        .arg(at("project"))
        .args(["/reset", "/t"])
        .output()
        .unwrap();
    junction("tools", r"project\bin");
    junction("chain", r"project\led");
    junction(r"project\led", "cargo");
    junction("safe", "cargo");
    let link = |to: &str, link: &str| symlink_file(at(to), at(link)).unwrap();
    link(r"project\bin\rustup.exe", r"files\rustup.exe");
    link(r"cargo\rustup.exe", r"project\out\rustup.exe");
    link(r"cargo\rustup.exe", r"own\rustup.exe");
    link(r"own\x.txt", r"project\out\x.exe.__target__");
    let led = opens(&at(r"chain\sub"), &data, &folder(r"cargo\sub"));
    let cases = [
        ("tools", false),
        ("chain", false),
        (r"project\led", false),
        ("files", false),
        (r"project\out", false),
        ("safe", true),
        ("own", true),
    ];
    let opened = cases.map(|(name, _)| {
        let home = folder(&format!(r"homes\{}\.rustup", name.replace(r"\", "-")));
        (name, opens(&at(name), &data, &home).unwrap())
    });
    let target = opens(&at(r"project\out"), &data, &at("python"));
    link(r"own\x.txt", r"own\x.exe.__target__");
    let legitimate = opens(&at("own"), &data, &at("python"));
    let _ = std::fs::remove_dir_all(&root);
    assert_eq!(ran.code, Some(0), "{}", ran.output);
    assert!(reset.status.success());
    assert!(!led.unwrap(), "a command's link opened its end");
    let targets = [target.unwrap(), legitimate.unwrap()];
    assert_eq!((opened, targets), (cases, [false, true]));
}

/// A drive letter for a folder (`subst`), taken off again on drop.
struct Drive(String);

impl Drive {
    fn of(folder: &Path) -> Self {
        let subst = |letter: &String| {
            let mut made = std::process::Command::new("subst");
            made.arg(letter).arg(folder).output().unwrap().status
        };
        let letter = ('D'..='Z').rev().map(|letter| format!("{letter}:"));
        let mut free = letter.filter(|letter| !Path::new(&format!(r"{letter}\")).exists());
        Self(free.find(|letter| subst(letter).success()).unwrap())
    }

    fn at(&self, name: &str) -> PathBuf {
        PathBuf::from(format!(r"{}\{name}", self.0))
    }
}

impl Drop for Drive {
    fn drop(&mut self) {
        let mut subst = std::process::Command::new("subst");
        // Ignored: the test's own outcome is what counts.
        let _ = subst.args([self.0.as_str(), "/d"]).output();
    }
}

/// A drive letter hides no commands' folder: neither where it stands for the
/// project itself, nor where what it stands for is reached by a link there;
/// one for a folder no command writes goes on.
#[test]
fn a_drive_on_a_commands_folder_opens_nothing() {
    let root = std::env::temp_dir().join(format!("cardwave-subst-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    let [data, project, cargo] = ["data", "project", r"tools\cargo"].map(|name| root.join(name));
    for folder in [&data, &project, &cargo] {
        std::fs::create_dir_all(folder).unwrap();
    }
    std::fs::write(cargo.join("rustup.exe"), "").unwrap();
    let ran = crate::run(
        &project,
        "echo x",
        Duration::from_secs(20),
        &AtomicBool::new(false),
    )
    .unwrap();
    let junction = std::process::Command::new("cmd")
        .args(["/c", "mklink", "/J"])
        .args([project.join("led"), root.join("tools")])
        .output()
        .unwrap();
    let reset = std::process::Command::new("icacls")
        .arg(&project)
        .arg("/reset")
        .output()
        .unwrap();
    let drives = [&project, &project.join(r"led\cargo"), &cargo].map(|folder| Drive::of(folder));
    let paths = [
        drives[0].at(r"led\cargo"),
        drives[1].at(""),
        drives[2].at(""),
    ];
    let mut at = 0;
    let opened = paths.map(|path| {
        at += 1;
        let home = root.join(format!(r"home{at}\.rustup"));
        std::fs::create_dir_all(&home).unwrap();
        opens(&path, &data, &home)
    });
    drop(drives);
    let _ = std::fs::remove_dir(project.join("led"));
    let _ = std::fs::remove_dir_all(&root);
    assert_eq!(ran.code, Some(0), "{}", ran.output);
    assert!(junction.status.success() && reset.status.success());
    assert_eq!(opened.map(Result::unwrap), [false, false, true]);
}

/// What lies in a container's own folder is a command's, though its access
/// list no longer says so.
#[test]
fn a_rustup_in_a_containers_own_folder_opens_nothing() {
    let root = std::env::temp_dir().join(format!("cardwave-kept-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    let [data, project, home] = ["data", "project", r"home\.rustup"].map(|name| root.join(name));
    for folder in [&data, &project, &home] {
        std::fs::create_dir_all(folder).unwrap();
    }
    let ran = crate::run(
        &project,
        r"mkdir %LOCALAPPDATA%\bin && echo x>%LOCALAPPDATA%\bin\rustup.exe && echo %LOCALAPPDATA%",
        Duration::from_secs(20),
        &AtomicBool::new(false),
    )
    .unwrap();
    let bin = Path::new(ran.output.trim()).join("bin");
    assert!(bin.join("rustup.exe").is_file(), "{}", ran.output);
    let stripped = std::process::Command::new("icacls")
        .arg(&bin)
        .args(["/inheritance:r", "/grant:r", "*S-1-5-11:(OI)(CI)F"])
        .output()
        .unwrap();
    let opened = opens(&bin, &data, &home);
    let _ = std::fs::remove_dir_all(&bin);
    let _ = std::fs::remove_dir_all(&root);
    assert!(stripped.status.success());
    assert!(!opened.unwrap(), "opened by a command's file");
}

/// A link a command hid from the server (no reading of its attributes, no
/// listing of its folder) opens nothing: what cannot be looked at is no
/// folder without links.
#[test]
fn a_hidden_link_opens_nothing() {
    without_backup_rights();
    let root = std::env::temp_dir().join(format!("cardwave-hidden-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    let [data, project, private] = ["data", "project", r"private\bin"].map(|name| root.join(name));
    for folder in [&data, &project, &private] {
        std::fs::create_dir_all(folder).unwrap();
    }
    let led = project.join("led");
    let ran = crate::run(
        &project,
        "echo x",
        Duration::from_secs(20),
        &AtomicBool::new(false),
    )
    .unwrap();
    let made = std::process::Command::new("cmd")
        .args(["/c", "mklink", "/J"])
        .args([&led, &root.join("private")])
        .output()
        .unwrap();
    let icacls = |path: &Path, rest: &[&str]| {
        let mut icacls = std::process::Command::new("icacls");
        icacls.arg(path).args(rest).output().unwrap().status
    };
    let hidden = [
        icacls(&led, &["/L", "/deny", "*S-1-1-0:(RA)"]),
        icacls(&project, &["/deny", "*S-1-1-0:(RD)"]),
    ];
    let unseen = led.symlink_metadata().is_err();
    let opened = opens(&led.join("bin"), &data, &private);
    icacls(&project, &["/remove:d", "*S-1-1-0"]);
    icacls(&led, &["/L", "/remove:d", "*S-1-1-0"]);
    let _ = std::fs::remove_dir(&led);
    let _ = std::fs::remove_dir_all(&root);
    assert_eq!(ran.code, Some(0), "{}", ran.output);
    assert!(made.status.success() && hidden.iter().all(|status| status.success()));
    assert!(unseen, "the link is not hidden");
    assert!(!opened.unwrap(), "a hidden link opened its end");
}

/// A project whose own folder became a link is still a commands' folder,
/// though what it leads to is none.
#[test]
fn a_project_turned_into_a_link_opens_nothing() {
    let root = std::env::temp_dir().join(format!("cardwave-turned-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    let [data, project, private] = ["data", "project", "private/bin"].map(|name| root.join(name));
    for folder in [&data, &project, &private] {
        std::fs::create_dir_all(folder).unwrap();
    }
    let ran = crate::run(
        &project,
        "echo x",
        Duration::from_secs(20),
        &AtomicBool::new(false),
    )
    .unwrap();
    std::fs::remove_dir_all(&project).unwrap();
    let made = std::process::Command::new("cmd")
        .args(["/c", "mklink", "/J"])
        .args([&project, &root.join("private")])
        .output()
        .unwrap();
    let opened = opens(&project.join("bin"), &data, &private);
    let _ = std::fs::remove_dir(&project);
    let _ = std::fs::remove_dir_all(&root);
    assert_eq!(ran.code, Some(0), "{}", ran.output);
    assert!(made.status.success());
    assert!(!opened.unwrap(), "the project's link opened its end");
}
