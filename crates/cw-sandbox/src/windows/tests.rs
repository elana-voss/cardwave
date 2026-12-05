//! The tests of the Windows sandbox's insides: what a container reaches of
//! the `PATH`, the copies of program folders, a command's output. Each
//! test's folders are a [`Root`], which on drop takes off the deny entries
//! set in it and removes its links, the copies and the folders it was told
//! of, then itself: a failing assert leaves nothing behind.

use std::cell::{Cell, RefCell};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::AtomicBool;
use std::time::Duration;

use super::{Capability, copy, installed, lets_in, reached, resolve};

/// A test's own empty folder in the temporary folder, and what is removed with it.
struct Root {
    path: PathBuf,
    /// Paths with a deny entry for everyone, and whether it is on a link itself.
    denied: RefCell<Vec<(PathBuf, bool)>>,
    links: RefCell<Vec<PathBuf>>,
    elsewhere: RefCell<Vec<PathBuf>>,
}

impl Root {
    fn new(name: &str) -> Self {
        let path = std::env::temp_dir().join(format!("cardwave-{name}-{}", std::process::id()));
        // Ignored: a test before left none as a rule.
        let _ = std::fs::remove_dir_all(&path);
        std::fs::create_dir_all(&path).unwrap();
        let (denied, links, elsewhere) = Default::default();
        Self {
            path,
            denied,
            links,
            elsewhere,
        }
    }

    fn at(&self, name: &str) -> PathBuf {
        self.path.join(name)
    }

    /// The folder `name`, made with what leads to it.
    fn folder(&self, name: &str) -> PathBuf {
        std::fs::create_dir_all(self.at(name)).unwrap();
        self.at(name)
    }

    fn folders<const N: usize>(&self, names: [&str; N]) -> [PathBuf; N] {
        names.map(|name| self.folder(name))
    }

    /// A junction at `link` that leads to `to`.
    fn junction(&self, link: &Path, to: &Path) {
        self.links.borrow_mut().push(link.to_path_buf());
        let made = Command::new("cmd")
            .args(["/c", "mklink", "/J"])
            .args([link, to])
            .output()
            .unwrap();
        assert!(made.status.success());
    }

    /// Denies everyone `right` on `path`, or on the link itself.
    fn deny(&self, path: &Path, link: bool, right: &str) {
        self.denied.borrow_mut().push((path.to_path_buf(), link));
        let deny = format!("*S-1-1-0:({right})");
        let link = link.then_some("/L");
        icacls(path, &[link.as_slice(), &["/deny", &deny]].concat());
    }

    /// Takes the deny entries [`Root::deny`] set on `path` off again.
    fn undeny(&self, path: &Path) {
        let mut denied = self.denied.borrow_mut();
        let at = denied
            .iter()
            .position(|(denied, _)| denied == path)
            .unwrap();
        let (path, link) = denied.remove(at);
        let link = link.then_some("/L");
        icacls(
            &path,
            &[link.as_slice(), &["/remove:d", "*S-1-1-0"]].concat(),
        );
    }

    /// `path`, outside the root, removed with it.
    fn also(&self, path: &Path) {
        self.elsewhere.borrow_mut().push(path.to_path_buf());
    }

    /// [`copy::copied`] with [`super::PROGRAMS`]; the copy is removed with the root.
    fn copied(&self, folder: &Path) -> anyhow::Result<PathBuf> {
        let copy = copy::copied(folder, &Capability::programs()?);
        if let Ok(copy) = &copy {
            self.also(copy);
        }
        copy
    }
}

impl Drop for Root {
    fn drop(&mut self) {
        // Ignored, all: the test's own outcome is what counts.
        for (path, link) in self.denied.take().into_iter().rev() {
            let mut icacls = Command::new("icacls");
            icacls.arg(path).args(link.then_some("/L"));
            let _ = icacls.args(["/remove:d", "*S-1-1-0"]).output();
        }
        for link in self.links.take().into_iter().rev() {
            let _ = std::fs::remove_dir(link);
        }
        for path in self.elsewhere.take() {
            let _ = std::fs::remove_dir_all(path);
        }
        let _ = std::fs::remove_dir_all(&self.path);
    }
}

/// icacls on `path` with `rest`, which succeeds.
fn icacls(path: &Path, rest: &[&str]) {
    let done = Command::new("icacls")
        .arg(path)
        .args(rest)
        .output()
        .unwrap();
    assert!(done.status.success(), "icacls {} {rest:?}", path.display());
}

/// `command` run in `folder`, as the chat runs it.
fn run(folder: &Path, command: &str) -> anyhow::Result<crate::Ran> {
    crate::run(
        folder,
        Path::new(""),
        command,
        Duration::from_secs(20),
        &AtomicBool::new(false),
    )
}

/// `command` run in `folder`, which succeeds: a command ran here.
fn ran(folder: &Path, command: &str) -> crate::Ran {
    let ran = run(folder, command).unwrap();
    assert_eq!(ran.code, Some(0), "{}", ran.output);
    ran
}

/// Whether [`super::PROGRAMS`] reaches `asked` once `folder` was looked at
/// ([`reached`]).
fn opens(folder: &Path, data: &Path, asked: &Path) -> anyhow::Result<bool> {
    let programs = Capability::programs()?;
    // Never the machine's own toolchains: `asked` is the tests' `.rustup`.
    let rustup = || Some(asked.to_path_buf()).filter(|asked| asked.ends_with(".rustup"));
    let reach = reached(folder, &programs, data, rustup);
    anyhow::ensure!(reach.is_some(), "not reached");
    lets_in(asked, programs.0)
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

/// What cmd writes that is not ASCII (a file's name with an umlaut, its
/// own messages on a Windows not in English) reaches the model whole.
#[test]
fn a_commands_output_keeps_letters_that_are_not_ascii() {
    let root = Root::new("letters");
    let ran = run(&root.path, "echo Straße üä").unwrap();
    assert_eq!((ran.code, ran.output.trim()), (Some(0), "Straße üä"));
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
    let root = Root::new("copy");
    let folder = &root.path;
    std::fs::create_dir_all(folder.join("lib")).unwrap();
    std::fs::write(folder.join("tool.exe"), "").unwrap();
    std::fs::write(folder.join("lib/part.js"), "one").unwrap();
    let copy = root.copied(folder).unwrap();
    std::fs::write(folder.join("lib/part.js"), "one, two").unwrap();
    assert_eq!(root.copied(folder).unwrap(), copy);
    let part = std::fs::read_to_string(copy.join("lib/part.js")).unwrap();
    assert_eq!(part, "one, two");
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
    let root = Root::new("cleaned");
    let folder = &root.path;
    std::fs::create_dir_all(folder.join("lib")).unwrap();
    std::fs::write(folder.join("tool.exe"), "tool").unwrap();
    std::fs::write(folder.join("lib/part.js"), "one").unwrap();
    let copy = root.copied(folder).unwrap();
    std::fs::remove_file(copy.join("lib/part.js")).unwrap();
    assert_eq!(root.copied(folder).unwrap(), copy);
    let part = std::fs::read_to_string(copy.join("lib/part.js"));
    assert_eq!(part.unwrap(), "one");
}

/// A folder that cannot be copied (it holds a junction) is not walked again
/// until its own files change.
#[test]
fn a_folder_that_cannot_be_copied_is_remembered() {
    let root = Root::new("junction");
    let folder = &root.path;
    let link = folder.join(r"lib\deep\link");
    let [_, other] = root.folders([r"lib\deep", "other"]);
    std::fs::write(folder.join("tool.exe"), "").unwrap();
    root.junction(&link, &other);
    assert!(root.copied(folder).is_err());
    // Deep in the tree, so the folder's own entries stay as they were.
    std::fs::remove_dir(&link).unwrap();
    let again = root.copied(folder);
    std::fs::write(folder.join("more.exe"), "new").unwrap();
    let changed = root.copied(folder);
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
    let root = Root::new("target");
    let [data, bin, launchers, runtime, private, program] = root.folders([
        "data",
        r"project\bin",
        "launchers",
        "runtime",
        "private",
        r"programs\open",
    ]);
    for folder in [&data, &bin, &launchers, &runtime, &private, &program] {
        std::fs::write(folder.join("python.exe"), "").unwrap();
    }
    let target = |folder: &Path| folder.join("python.exe").display().to_string();
    ran(
        &root.at("project"),
        &format!("echo {}>bin\\x.__target__", target(&private)),
    );
    std::fs::write(launchers.join("python.exe.__target__"), target(&runtime)).unwrap();
    // A name with no program behind it opens nothing either.
    std::fs::write(
        program.join("a.exe.__target__"),
        private.join("a.exe").display().to_string(),
    )
    .unwrap();
    assert!(
        !opens(&bin, &data, &private).unwrap(),
        "opened by a command's file"
    );
    assert!(
        !opens(&program, &data, &private).unwrap(),
        "opened without a program"
    );
    icacls(&root.at("project"), &["/reset", "/t"]);
    let stripped = opens(&bin, &data, &private);
    assert!(!stripped.unwrap(), "opened by a stripped folder's file");
    assert!(
        opens(&launchers, &data, &runtime).unwrap(),
        "the runtime is closed"
    );
}

/// Two spellings of one folder share its copy, which is not made anew.
#[test]
fn a_folder_spelled_in_another_case_is_not_copied_anew() {
    let root = Root::new("spelled");
    let folder = &root.path;
    std::fs::write(folder.join("tool.exe"), "tool").unwrap();
    let copy = root.copied(folder).unwrap();
    // As long as the tool, so the copy still counts as whole.
    std::fs::write(copy.join("tool.exe"), "kept").unwrap();
    let other = root.copied(&folder.with_file_name(upper(folder)));
    let held = std::fs::read_to_string(copy.join("tool.exe"));
    assert_eq!(other.unwrap(), copy);
    assert_eq!(held.unwrap(), "kept", "copied anew");
}

/// A folder with a subfolder the server may not read is not walked again
/// until its own files change, however it is spelled.
#[test]
fn a_folder_that_may_not_be_read_is_remembered() {
    without_backup_rights();
    let root = Root::new("denied");
    let folder = &root.path;
    let deep = root.folder(r"lib\deep");
    std::fs::write(folder.join("tool.exe"), "").unwrap();
    root.deny(&deep, false, "RD");
    let denied = root.copied(folder);
    root.undeny(&deep);
    let again = root.copied(folder);
    let spelled = root.copied(&folder.with_file_name(upper(folder)));
    std::fs::write(folder.join("more.exe"), "new").unwrap();
    let changed = root.copied(folder);
    assert!(denied.is_err(), "the subfolder was read");
    assert!(again.is_err(), "walked again");
    assert!(spelled.is_err(), "walked again in another spelling");
    assert!(changed.is_ok());
}

/// A `.__target__` file opens only a Python's folder, none of another
/// program, whoever wrote the file.
#[test]
fn a_target_file_opens_only_a_pythons_folder() {
    let root = Root::new("python");
    let data = root.folder("data");
    let names = [
        ("tool.exe", false),
        ("python.cmd", false),
        ("mypython.exe", false),
        ("pythonw.exe", true),
        ("Python3.13t.EXE", true),
        ("pypy3.exe", true),
    ];
    let opened = names.map(|(name, _)| {
        let [bin, folder] = ["bin", "folder"].map(|part| root.folder(&format!(r"{name}\{part}")));
        for folder in [&bin, &folder] {
            std::fs::write(folder.join(name), "").unwrap();
        }
        let target = folder.join(name).display().to_string();
        std::fs::write(bin.join("x.exe.__target__"), target).unwrap();
        (name, opens(&bin, &data, &folder).unwrap())
    });
    assert_eq!(opened, names);
}

/// A `rustup.exe` opens rustup's toolchains only where no command can have
/// written it.
#[test]
fn a_rustup_a_command_wrote_opens_nothing() {
    let root = Root::new("rustup");
    let [data, bin, cargo, private, toolchains] = root.folders([
        "data",
        r"project\bin",
        "cargo",
        r"one\.rustup",
        r"two\.rustup",
    ]);
    ran(&root.at("project"), "echo x>bin\\rustup.exe");
    std::fs::write(cargo.join("rustup.exe"), "").unwrap();
    assert!(
        !opens(&bin, &data, &private).unwrap(),
        "opened by a command's file"
    );
    let legitimate = opens(&cargo, &data, &toolchains);
    assert!(legitimate.unwrap(), "the toolchains are closed");
    let theirs = root.folder(r"project\.rustup");
    let led = opens(&cargo, &data, &theirs);
    assert!(!led.unwrap(), "a commands' folder of toolchains is open");
}

/// Neither does one, or a `.__target__` file, reached by a link: a `PATH`
/// folder that leads into a commands' folder, a file that leads there, nor
/// one that leads out of there; a link no command made goes on.
#[test]
fn a_link_past_a_commands_folder_opens_nothing() {
    use std::os::windows::fs::symlink_file;
    let root = Root::new("links");
    let at = |name: &str| root.at(name);
    let [data, ..] = root.folders([
        "data",
        r"project\bin",
        r"project\out",
        "cargo",
        "files",
        "own",
    ]);
    ran(&at("project"), r"echo x>bin\rustup.exe");
    std::fs::write(at(r"cargo\rustup.exe"), "").unwrap();
    let python = root.folder("python").join("python.exe");
    std::fs::write(&python, "").unwrap();
    std::fs::write(at(r"own\x.txt"), python.display().to_string()).unwrap();
    icacls(&at("project"), &["/reset", "/t"]);
    let junction = |link: &str, to: &str| root.junction(&at(link), &at(to));
    junction("tools", r"project\bin");
    junction("chain", r"project\led");
    junction(r"project\led", "cargo");
    junction("safe", "cargo");
    let link = |to: &str, link: &str| symlink_file(at(to), at(link)).unwrap();
    link(r"project\bin\rustup.exe", r"files\rustup.exe");
    link(r"cargo\rustup.exe", r"project\out\rustup.exe");
    link(r"cargo\rustup.exe", r"own\rustup.exe");
    link(r"own\x.txt", r"project\out\x.exe.__target__");
    let led = opens(&at(r"chain\sub"), &data, &root.folder(r"cargo\sub"));
    assert!(!led.unwrap(), "a command's link opened its end");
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
        let home = root.folder(&format!(r"homes\{}\.rustup", name.replace(r"\", "-")));
        (name, opens(&at(name), &data, &home).unwrap())
    });
    let target = opens(&at(r"project\out"), &data, &at("python"));
    link(r"own\x.txt", r"own\x.exe.__target__");
    let legitimate = opens(&at("own"), &data, &at("python"));
    let targets = [target.unwrap(), legitimate.unwrap()];
    assert_eq!((opened, targets), (cases, [false, true]));
}

/// A drive letter for a folder (`subst`), taken off again on drop.
struct Drive(String);

impl Drive {
    fn of(folder: &Path) -> Self {
        let subst = |letter: &String| {
            let mut made = Command::new("subst");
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
        let mut subst = Command::new("subst");
        // Ignored: the test's own outcome is what counts.
        let _ = subst.args([self.0.as_str(), "/d"]).output();
    }
}

/// A drive letter hides no commands' folder: neither where it stands for the
/// project itself, nor where what it stands for is reached by a link there;
/// one for a folder no command writes goes on.
#[test]
fn a_drive_on_a_commands_folder_opens_nothing() {
    let root = Root::new("subst");
    let [data, project, cargo] = root.folders(["data", "project", r"tools\cargo"]);
    std::fs::write(cargo.join("rustup.exe"), "").unwrap();
    ran(&project, "echo x");
    root.junction(&project.join("led"), &root.at("tools"));
    icacls(&project, &["/reset"]);
    let drives = [&project, &project.join(r"led\cargo"), &cargo].map(|folder| Drive::of(folder));
    let paths = [
        drives[0].at(r"led\cargo"),
        drives[1].at(""),
        drives[2].at(""),
    ];
    let mut at = 0;
    let opened = paths.map(|path| {
        at += 1;
        let home = root.folder(&format!(r"home{at}\.rustup"));
        opens(&path, &data, &home)
    });
    assert_eq!(opened.map(Result::unwrap), [false, false, true]);
}

/// What lies in a container's own folder is a command's, though its access
/// list no longer says so.
#[test]
fn a_rustup_in_a_containers_own_folder_opens_nothing() {
    let root = Root::new("kept");
    let [data, project, home] = root.folders(["data", "project", r"home\.rustup"]);
    let ran = ran(
        &project,
        r"mkdir %LOCALAPPDATA%\bin && echo x>%LOCALAPPDATA%\bin\rustup.exe && echo %LOCALAPPDATA%",
    );
    let bin = Path::new(ran.output.trim()).join("bin");
    root.also(&bin);
    assert!(bin.join("rustup.exe").is_file(), "{}", ran.output);
    icacls(&bin, &["/inheritance:r", "/grant:r", "*S-1-5-11:(OI)(CI)F"]);
    let opened = opens(&bin, &data, &home);
    assert!(!opened.unwrap(), "opened by a command's file");
}

/// A link a command hid from the server (no reading of its attributes, no
/// listing of its folder) opens nothing: what cannot be looked at is no
/// folder without links.
#[test]
fn a_hidden_link_opens_nothing() {
    without_backup_rights();
    let root = Root::new("hidden");
    let [data, project, private] = root.folders(["data", "project", r"private\bin"]);
    let led = project.join("led");
    ran(&project, "echo x");
    root.junction(&led, &root.at("private"));
    root.deny(&led, true, "RA");
    root.deny(&project, false, "RD");
    assert!(led.symlink_metadata().is_err(), "the link is not hidden");
    let opened = opens(&led.join("bin"), &data, &private);
    assert!(!opened.unwrap(), "a hidden link opened its end");
}

/// A project whose own folder became a link is still a commands' folder,
/// though what it leads to is none.
#[test]
fn a_project_turned_into_a_link_opens_nothing() {
    let root = Root::new("turned");
    let [data, project, private] = root.folders(["data", "project", "private/bin"]);
    ran(&project, "echo x");
    std::fs::remove_dir_all(&project).unwrap();
    root.junction(&project, &root.at("private"));
    let opened = opens(&project.join("bin"), &data, &private);
    assert!(!opened.unwrap(), "the project's link opened its end");
}
