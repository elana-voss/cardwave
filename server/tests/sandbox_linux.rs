//! The sandbox on Linux (`sandbox_linux.rs`): a command reaches its folder and
//! no other, a team's the internet but not this computer, the server's programs
//! and node with a folder of its own but nothing by what a command wrote, also
//! after a cleared cache or a move; its signals to a group are the kernel's,
//! and it ends at its time, at its caps of processes and memory and with the
//! server. Built on Linux alone; needs the user's systemd manager, as the
//! sandbox does. Each test gives its commands a data folder of its own (the
//! marks). Tests of the server ending, its manager refusing, another session
//! bus or a cleared cache run this binary again as the server (the last three
//! by `as_server`).

#![cfg(target_os = "linux")]

mod common;

use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use std::time::Duration;

use common::Folder;

/// How long a team command may take to start (as in `coding.rs`).
const COMMAND_START: Duration = Duration::from_secs(120);

#[test]
fn a_command_on_linux_reaches_its_folder_and_no_other() {
    let inside = Folder::new("inside");
    let outside = Folder::new("outside");
    let data = Folder::new("inside-data");
    let secret = outside.0.join("secret.txt");
    std::fs::write(&secret, "the secret").unwrap();
    let time = Duration::from_secs(20);
    let run = |folder: &Folder, command: &str| {
        cw_sandbox::run(&folder.0, &data.0, command, time, &AtomicBool::new(false)).unwrap()
    };

    let ran = run(&inside, "echo made > made.txt && cat made.txt");
    assert_eq!(ran.code, Some(0), "{}", ran.output);
    assert_eq!(ran.output.trim(), "made");
    let ran = run(&inside, cw_sandbox::LISTING);
    assert_eq!(
        (ran.code, ran.output.trim()),
        (Some(0), "made.txt"),
        "{}",
        ran.output
    );

    let ran = run(&inside, &format!("cat '{}'", secret.display()));
    assert!(!ran.output.contains("the secret"), "{}", ran.output);
    assert_ne!(ran.code, Some(0));
    let ran = run(&inside, &format!("ls '{}'", outside.0.display()));
    assert!(!ran.output.contains("secret.txt"), "{}", ran.output);
    assert_ne!(ran.code, Some(0));

    let planted = outside.0.join("planted.txt");
    let ran = run(&inside, &format!("echo x > '{}'", planted.display()));
    assert!(!planted.exists(), "{}", ran.output);
    let ran = run(&inside, &format!("rm -f '{}'", secret.display()));
    assert!(secret.exists(), "{}", ran.output);

    // A file's mode, times and length outside are not changed; inside they are.
    use std::os::unix::fs::{MetadataExt, PermissionsExt};
    let before = std::fs::metadata(&secret).unwrap();
    for change in ["chmod 000", "touch -d 2000-01-01", "truncate -s 0"] {
        let ran = run(&inside, &format!("{change} '{}'", secret.display()));
        assert!(
            ran.output.contains("Permission denied"),
            "{change}: {}",
            ran.output
        );
        assert_ne!(ran.code, Some(0), "{change}");
    }
    let after = std::fs::metadata(&secret).unwrap();
    assert_eq!(
        (after.mode(), after.mtime(), after.len()),
        (before.mode(), before.mtime(), before.len())
    );
    let ran = run(
        &inside,
        "chmod +x made.txt && truncate -s 2 made.txt && touch -d 2000-01-01 made.txt",
    );
    assert_eq!(ran.code, Some(0), "{}", ran.output);
    let made = std::fs::metadata(inside.0.join("made.txt")).unwrap();
    assert_eq!(made.permissions().mode() & 0o100, 0o100);
    // 2000-01-01 in any time zone, before 2001-09-09.
    assert!(made.mtime() < 1_000_000_000, "{}", made.mtime());
    assert_eq!(made.len(), 2);

    // A tree with a link is copied with its times; a link's own times change
    // inside alone, never its target's outside nor a link outside.
    let ran = run(
        &inside,
        &format!(
            "mkdir tree && ln -s made.txt tree/link && ln -s '{}' away && cp -a tree copy \
             && tar cf t.tar tree && mkdir un && tar xf t.tar -C un && touch -h -d 2000-01-01 away",
            secret.display()
        ),
    );
    assert_eq!(ran.code, Some(0), "{}", ran.output);
    let link = std::fs::symlink_metadata(inside.0.join("away")).unwrap();
    assert!(link.mtime() < 1_000_000_000, "{}", link.mtime());
    assert_eq!(std::fs::metadata(&secret).unwrap().mtime(), before.mtime());
    std::os::unix::fs::symlink(&secret, outside.0.join("link")).unwrap();
    let ran = run(
        &inside,
        &format!(
            "touch -h -d 2000-01-01 '{}'",
            outside.0.join("link").display()
        ),
    );
    assert!(ran.output.contains("Permission denied"), "{}", ran.output);

    // No network for a plain command, and no way to leave the process group.
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    let ran = run(
        &inside,
        &format!("bash -c 'exec 3<>/dev/tcp/127.0.0.1/{port}' && echo reached"),
    );
    assert!(!ran.output.contains("reached"), "{}", ran.output);
    assert!(ran.output.contains("Permission denied"), "{}", ran.output);
    let ran = run(&inside, "setsid sh -c 'echo left' || echo kept");
    assert!(ran.output.contains("kept"), "{}", ran.output);
    assert!(!ran.output.contains("left"), "{}", ran.output);
    // A signal to the lowest group there is ends neither the call nor the server's watch.
    // sh's own kill refuses the number before any call: python3 makes it.
    if std::path::Path::new("/usr/bin/python3").exists() {
        // A chmod after it is the server's to do: it fails where its watch ended.
        let lowest = "touch low.txt; python3 -c 'import os; os.kill(-2147483648, 0)'; chmod +x low.txt && echo next";
        let ran = run(&inside, lowest);
        assert!(ran.output.contains("next"), "{}", ran.output);
        assert!(ran.output.contains("Error"), "{}", ran.output);
    } else {
        eprintln!("skipped: the lowest group's signal, python3 not installed on this computer");
    }
    let ran = run(&inside, "env");
    assert!(!ran.output.contains("CARGO"), "{}", ran.output);

    let made = inside.0.join("made.txt");
    let ran = run(&outside, &format!("cat '{}'", made.display()));
    assert!(ran.output.contains("Permission denied"), "{}", ran.output);
    assert_ne!(ran.code, Some(0));
}

#[test]
fn a_teams_command_on_linux_reaches_the_internet_but_not_this_computer() {
    let inside = Folder::new("internet");
    let data = Folder::new("internet-data");
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    let reach = cw_sandbox::Reach {
        network: true,
        programs: true,
        data: data.0.clone(),
    };
    // The internet itself was measured by hand (curl to an https site: 200); no test asks it.
    let command = format!("bash -c 'exec 3<>/dev/tcp/127.0.0.1/{port}' && echo reached");
    let ran = cw_sandbox::run_with(
        &inside.0,
        &command,
        Duration::from_secs(30),
        &AtomicBool::new(false),
        reach,
    )
    .unwrap();
    assert!(
        ran.output.contains("Network is unreachable"),
        "{}",
        ran.output
    );
    assert!(!ran.output.contains("reached"), "{}", ran.output);
}

#[test]
fn a_teams_command_on_linux_has_the_servers_programs_and_a_folder_of_its_own() {
    let folder = Folder::new("reach");
    let data = Folder::new("reach-data");
    let run = |reach| {
        let command =
            r#"echo "$PATH"; echo "[$HOME]"; echo kept > "$HOME/kept.txt" && cat "$HOME/kept.txt""#;
        cw_sandbox::run_with(
            &folder.0,
            command,
            Duration::from_secs(20),
            &AtomicBool::new(false),
            reach,
        )
        .unwrap()
    };
    let host = std::env::var("PATH").unwrap();
    // The system's own folders are on every command's PATH.
    let system = [
        "/usr/local/sbin",
        "/usr/local/bin",
        "/usr/sbin",
        "/usr/bin",
        "/sbin",
        "/bin",
    ];
    let granted = |part: &&str| {
        !system.contains(part) && cw_sandbox::grantable(std::path::Path::new(part), &data.0)
    };
    let last = host.split(':').rfind(granted).map(str::to_string);
    let reached = run(cw_sandbox::Reach {
        network: false,
        programs: true,
        data: data.0.clone(),
    });
    assert!(!reached.output.contains("[]"), "{}", reached.output);
    assert_eq!(reached.code, Some(0), "{}", reached.output);
    let bare = run(cw_sandbox::Reach {
        data: data.0.clone(),
        ..cw_sandbox::Reach::default()
    });
    assert!(bare.output.contains("[]"), "{}", bare.output);
    assert_ne!(bare.code, Some(0), "{}", bare.output);
    if let Some(last) = last {
        assert!(reached.output.contains(&last), "{}", reached.output);
        assert!(!bare.output.contains(&last), "{}", bare.output);
    }
}

#[test]
fn a_teams_command_on_linux_runs_node_and_npm_where_they_are_installed_and_reads_no_other_file() {
    let installed = std::env::split_paths(&std::env::var_os("PATH").unwrap())
        .any(|folder| folder.join("node").is_file() && folder.join("npm").is_file());
    let folder = Folder::new("node");
    let other = Folder::new("node-other");
    let data = Folder::new("node-data");
    std::fs::write(other.0.join("secret.txt"), "kept").unwrap();
    let run = |command: &str| {
        let reach = cw_sandbox::Reach {
            network: false,
            programs: true,
            data: data.0.clone(),
        };
        cw_sandbox::run_with(
            &folder.0,
            command,
            COMMAND_START,
            &AtomicBool::new(false),
            reach,
        )
        .unwrap()
    };
    let secret = run(&format!("cat '{}/secret.txt'", other.path()));
    assert!(!secret.output.contains("kept"), "{}", secret.output);
    assert!(
        secret.output.contains("Permission denied"),
        "{}",
        secret.output
    );
    let own = run("echo mine > own.txt && cat own.txt");
    assert_eq!(own.output.trim(), "mine", "{}", own.output);
    if !installed {
        eprintln!("skipped: node and npm, not installed on this computer");
        return;
    }
    let ran = run(r#"node -e "console.log(1)" && npm --version"#);
    assert_eq!(ran.code, Some(0), "{}", ran.output);
    assert_eq!(ran.output.lines().next(), Some("1"), "{}", ran.output);
}

#[test]
fn a_command_on_linux_that_runs_too_long_is_ended() {
    let inside = Folder::new("long");
    let data = Folder::new("long-data");
    // A child that would outlive the shell, also in a session of its own, is ended with it.
    let sleep = "sleep 1093 & setsid sleep 1094 & while :; do :; done";
    let left = || {
        let found = std::process::Command::new("pgrep")
            .args(["-f", "sleep 109[34]"])
            .output()
            .unwrap();
        String::from_utf8_lossy(&found.stdout).trim().to_string()
    };
    let began = std::time::Instant::now();
    let ran = cw_sandbox::run(
        &inside.0,
        &data.0,
        sleep,
        Duration::from_secs(2),
        &AtomicBool::new(false),
    )
    .unwrap();
    assert_eq!(ran.code, None, "{}", ran.output);
    assert!(began.elapsed() < Duration::from_secs(10));
    assert_eq!(left(), "", "{}", ran.output);

    let stopped = Arc::new(AtomicBool::new(false));
    let stop = stopped.clone();
    std::thread::spawn(move || {
        std::thread::sleep(Duration::from_secs(1));
        stop.store(true, std::sync::atomic::Ordering::Relaxed);
    });
    let began = std::time::Instant::now();
    let ran =
        cw_sandbox::run(&inside.0, &data.0, sleep, Duration::from_secs(60), &stopped).unwrap();
    assert_eq!(ran.code, None, "{}", ran.output);
    assert!(began.elapsed() < Duration::from_secs(10));
}

/// A command and all it starts hold at most the sandbox's 512 processes and
/// threads (`TASKS` in `linux/scope.rs`): a fork bomb stops.
#[test]
fn a_command_on_linux_cannot_start_more_processes_than_its_cap() {
    let inside = Folder::new("processes");
    let data = Folder::new("processes-data");
    let command = "n=0; while [ $n -lt 1024 ]; do sleep 60 >/dev/null 2>&1 & n=$((n+1)); echo $n; done; echo all started";
    let ran = cw_sandbox::run(
        &inside.0,
        &data.0,
        command,
        Duration::from_secs(60),
        &AtomicBool::new(false),
    )
    .unwrap();
    let started: u32 = ran
        .output
        .lines()
        .rev()
        .find_map(|line| line.trim().parse().ok())
        .unwrap_or(0);
    assert!(!ran.output.contains("all started"), "{started} started");
    assert!(
        started < 1024 && started > 100,
        "{started} started: {}",
        ran.output
    );
}

/// A command and all it starts hold 1 GiB of memory together (`MEMORY` in
/// `linux/scope.rs`), as on Windows: of two processes of 600 MB each (`tail`
/// keeps the last bytes it read), at most one ends.
#[test]
fn a_command_on_linux_holds_its_memory_with_all_it_starts() {
    let inside = Folder::new("memory");
    let data = Folder::new("memory-data");
    let take = "head -c 600000000 /dev/zero | tail -c 600000000 >/dev/null";
    let command = format!("{take} && echo one & {take} && echo two & wait");
    let ran = cw_sandbox::run(
        &inside.0,
        &data.0,
        &command,
        Duration::from_secs(60),
        &AtomicBool::new(false),
    )
    .unwrap();
    assert!(
        !(ran.output.contains("one") && ran.output.contains("two")),
        "both ran: {:?} {}",
        ran.code,
        ran.output
    );
}

/// `timeout` running out ends what it started alone: the line goes on. What
/// is in a process group of its own still ends with the command, and signals
/// only the command's.
#[test]
fn a_command_on_linux_goes_on_after_timeout_and_ends_what_is_under_it() {
    let inside = Folder::new("timeout");
    let data = Folder::new("timeout-data");
    let run = |command: &str, seconds| {
        let time = Duration::from_secs(seconds);
        cw_sandbox::run(&inside.0, &data.0, command, time, &AtomicBool::new(false)).unwrap()
    };
    let ran = run("timeout 1 sleep 100; echo after $?", 20);
    assert_eq!(
        (ran.code, ran.output.trim()),
        (Some(0), "after 124"),
        "{}",
        ran.output
    );
    let ran = run("timeout 100 sleep 100 & kill $!; wait $!; echo $?", 20);
    assert_eq!(ran.output.lines().last(), Some("143"), "{}", ran.output);

    // In a group of its own, forked twice, in the background: all ended.
    let left = || {
        let found = std::process::Command::new("pgrep")
            .args(["-f", "sleep 110[0-3]"])
            .output()
            .unwrap();
        String::from_utf8_lossy(&found.stdout).trim().to_string()
    };
    let nested = "timeout 900 sh -c '(sleep 1100 &); timeout 900 sleep 1101 & wait' & ";
    let began = std::time::Instant::now();
    let ran = run(&format!("{nested} sleep 1102"), 2);
    assert_eq!(ran.code, None, "{}", ran.output);
    assert!(began.elapsed() < Duration::from_secs(10));
    assert_eq!(left(), "", "{}", ran.output);
    let ran = run(&format!("{nested} sleep 1"), 20);
    assert_eq!(ran.code, Some(0), "{}", ran.output);
    assert_eq!(left(), "", "{}", ran.output);

    let mut other = std::process::Command::new("sleep")
        .arg("1103")
        .spawn()
        .unwrap();
    let pid = other.id();
    let ran = run(
        &format!("timeout 5 kill {pid}; timeout 5 kill -- -{pid}"),
        20,
    );
    assert!(other.try_wait().unwrap().is_none(), "{}", ran.output);
    if std::path::Path::new("/usr/bin/python3").exists() {
        // Only a new group of the caller's own is made, none joined; its
        // parent signals it.
        let group = std::fs::read_to_string(format!("/proc/{pid}/stat")).unwrap();
        let group = group.split(' ').nth(4).unwrap().to_string();
        let script = format!(
            "import os,subprocess
try: os.setpgid(0, {group}); print('joined')
except PermissionError: print('refused')
p=subprocess.Popen(['sleep','1103'], preexec_fn=os.setpgrp)
os.killpg(p.pid, 9); print(p.wait())
try: os.killpg({group}, 0); print('reached')
except ProcessLookupError: print('kept')"
        );
        std::fs::write(inside.0.join("groups.py"), script).unwrap();
        let ran = run("python3 groups.py", 20);
        assert_eq!(
            ran.output.split_whitespace().collect::<Vec<_>>(),
            ["refused", "-9", "kept"],
            "{}",
            ran.output
        );
    } else {
        eprintln!("skipped: joining a group, python3 not installed on this computer");
    }
    other.kill().unwrap();
    other.wait().unwrap();
}

/// A group's signal: a child that ended unreaped takes it, a group that is
/// gone is told so, and `SIGKILL` ends what its processes fork meanwhile.
#[test]
fn a_command_on_linux_signals_a_group_that_ended_or_that_forks() {
    if !std::path::Path::new("/usr/bin/python3").exists() {
        eprintln!("skipped: no python3 on this computer");
        return;
    }
    let inside = Folder::new("forks");
    let data = Folder::new("forks-data");
    let run = |name: &str, script: &str| {
        std::fs::write(inside.0.join(name), script).unwrap();
        let time = Duration::from_secs(30);
        let stopped = AtomicBool::new(false);
        let command = format!("python3 {name}");
        let ran = cw_sandbox::run(&inside.0, &data.0, &command, time, &stopped).unwrap();
        ran.output.trim().to_string()
    };
    let ended = run(
        "ended.py",
        "import os,subprocess,time
p=subprocess.Popen(['true'], preexec_fn=os.setpgrp)
time.sleep(1)
for wait in (False, True):
    if wait: p.wait()
    try: os.killpg(p.pid, 15); print('taken')
    except PermissionError: print('refused')
    except ProcessLookupError: print('gone')",
    );
    // A child whose parent is killed under it stays; the others end at once.
    let forks = run(
        "forks.py",
        "import os,time
leader=os.fork()
if leader==0:
    os.setpgrp()
    for _ in range(30):
        if os.fork()==0: break
    while True:
        parent=os.getpid()
        if os.fork()==0:
            time.sleep(0.005)
            if os.getppid()!=parent: time.sleep(60)
            os._exit(0)
        os.wait()
time.sleep(1)
os.killpg(leader, 9)
os.waitpid(leader, 0)
time.sleep(1)
try: os.killpg(leader, 0); print('left')
except OSError: print('all ended')",
    );
    assert_eq!((&*ended, &*forks), ("taken\ngone", "all ended"));
}

/// The server killed, what runs under `timeout` ends with it (see the test below).
#[test]
fn a_command_on_linux_under_timeout_ends_with_the_server() {
    const NAME: &str = "a_command_on_linux_under_timeout_ends_with_the_server";
    if let Some(folder) = std::env::var_os("CW_SERVER_ENDS") {
        // Ignored: this process is killed while it runs.
        // The parent's `<folder>-data`.
        let data =
            std::path::PathBuf::from(format!("{}-data", std::path::Path::new(&folder).display()));
        let _ = cw_sandbox::run(
            std::path::Path::new(&folder),
            &data,
            "timeout 900 sh -c 'sleep 1104 & echo started > started; wait'",
            Duration::from_secs(60),
            &AtomicBool::new(false),
        );
        return;
    }
    let folder = Folder::new("timeout-server-ends");
    let _data = Folder::new("timeout-server-ends-data");
    let mut server = std::process::Command::new(std::env::current_exe().unwrap())
        .args([NAME, "--exact", "--test-threads=1"])
        .env("CW_SERVER_ENDS", &folder.0)
        .stdout(std::process::Stdio::null())
        .spawn()
        .unwrap();
    let began = std::time::Instant::now();
    while !folder.0.join("started").exists() && began.elapsed() < Duration::from_secs(20) {
        std::thread::sleep(Duration::from_millis(100));
    }
    // Its own group, not the command's, or the test shows nothing.
    let groups = std::process::Command::new("pgrep")
        .args(["-f", "timeout 900 sh -c sleep 1104"])
        .output()
        .unwrap();
    assert!(!groups.stdout.is_empty(), "the command never started");
    server.kill().unwrap();
    server.wait().unwrap();
    std::thread::sleep(Duration::from_secs(2));
    let left = std::process::Command::new("pgrep")
        .args(["-f", "-l", "sleep 1104"])
        .output()
        .unwrap();
    assert!(
        left.stdout.is_empty(),
        "{}",
        String::from_utf8_lossy(&left.stdout)
    );
}

/// A command whose folder is gone names the folder, as the file tools do.
#[test]
fn a_command_on_linux_in_a_folder_that_is_gone_says_so() {
    let folder = Folder::new("gone");
    let data = Folder::new("gone-data");
    let gone = folder.0.join("gone");
    let time = Duration::from_secs(20);
    let error = cw_sandbox::run(&gone, &data.0, "echo ran", time, &AtomicBool::new(false))
        .expect_err("the command ran in no folder");
    // Nor without a data folder to mark its own in.
    let unmarked = cw_sandbox::run(
        &folder.0,
        &gone,
        "echo ran > ran.txt",
        time,
        &AtomicBool::new(false),
    );
    assert!(unmarked.is_err() && !folder.0.join("ran.txt").exists());
    let code = cw_core::coded(&error).map(|fail| fail.code);
    assert_eq!(code, Some(cw_core::Code::NotReadable), "{error:#}");
}

/// A link of a `PATH` folder lets in a program's package, a scoped one's too
/// and however deep its file; a folder it leads to, or a file that is no
/// program, it does not. Run again as the server with that folder on `PATH`.
#[test]
fn a_teams_command_on_linux_reads_a_linked_programs_package_but_no_linked_folder() {
    const NAME: &str =
        "a_teams_command_on_linux_reads_a_linked_programs_package_but_no_linked_folder";
    if let Some(root) = std::env::var_os("CW_LINKS") {
        let root = std::path::PathBuf::from(root);
        let data = Folder::new("links-data");
        let run = |command: &str| {
            let reach = cw_sandbox::Reach {
                network: false,
                programs: true,
                data: data.0.clone(),
            };
            let time = Duration::from_secs(20);
            let folder = root.join("work");
            let stopped = AtomicBool::new(false);
            cw_sandbox::run_with(&folder, command, time, &stopped, reach).unwrap()
        };
        for program in ["ng", "deep", "plain", "venv-tool"] {
            let ran = run(program);
            assert_eq!(ran.output.trim(), "its data", "{program}: {}", ran.output);
        }
        for secret in ["Documents/secret.txt", "note.txt"] {
            let ran = run(&format!("cat '{}'", root.join(secret).display()));
            assert!(ran.output.contains("Permission denied"), "{}", ran.output);
        }
        return;
    }
    use std::os::unix::fs::{PermissionsExt, symlink};
    let root = Folder::new("links");
    let write = |path: &str, text: &str, mode| {
        let path = root.0.join(path);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, text).unwrap();
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(mode)).unwrap();
    };
    write("work/x", "", 0o644);
    let modules = "lib/node_modules";
    for (link, package, program) in [
        ("ng", format!("{modules}/@angular/cli"), "bin/ng.js"),
        ("deep", format!("{modules}/deep"), "dist/bin/cli.js"),
        ("plain", format!("{modules}/plain"), "bin/plain"),
        ("venv-tool", "venvs/tool".to_string(), "bin/tool"),
    ] {
        let data = root.0.join(&package).join("data.txt");
        let script = format!("#!/bin/sh\ncat '{}'\n", data.display());
        write(&format!("{package}/data.txt"), "its data", 0o644);
        write(&format!("{package}/{program}"), &script, 0o755);
        std::fs::create_dir_all(root.0.join("bin")).unwrap();
        symlink(
            root.0.join(&package).join(program),
            root.0.join("bin").join(link),
        )
        .unwrap();
    }
    write("venvs/tool/pyvenv.cfg", "", 0o644);
    write("Documents/secret.txt", "secret", 0o644);
    write("note.txt", "secret", 0o644);
    symlink(root.0.join("Documents"), root.0.join("bin/docs")).unwrap();
    symlink(root.0.join("note.txt"), root.0.join("bin/note")).unwrap();
    let mut path = root.0.join("bin").into_os_string();
    path.push(":");
    path.push(std::env::var_os("PATH").unwrap());
    let status = as_server(NAME, &[("CW_LINKS", root.0.as_ref()), ("PATH", &path)]);
    assert!(status.success(), "a link lets in too much or too little");
}

/// What a command could have written on the server's `PATH` (a link, the
/// folder itself, a `rustup`), in its folder or another command's, lets
/// nothing in. Run again as the server with such folders on `PATH`.
#[test]
fn a_teams_command_on_linux_is_let_into_nothing_by_what_a_command_wrote() {
    const NAME: &str = "a_teams_command_on_linux_is_let_into_nothing_by_what_a_command_wrote";
    if let Some(root) = std::env::var_os("CW_WRITTEN") {
        let root = std::path::PathBuf::from(root);
        let data = Folder::new("written-data");
        let run = |folder: &str, command: &str| {
            let reach = cw_sandbox::Reach {
                network: false,
                programs: true,
                data: data.0.clone(),
            };
            let time = Duration::from_secs(20);
            let stopped = AtomicBool::new(false);
            let ran =
                cw_sandbox::run_with(&root.join(folder), command, time, &stopped, reach).unwrap();
            ran.output.trim().to_string()
        };
        let at = |path: &str| root.join(path).display().to_string();
        for (folder, pkg, docs) in [("work", "a", "docs-a"), ("other", "b", "docs-b")] {
            let made = run(
                folder,
                &format!(
                    "mkdir bin && printf '#!/bin/sh\necho own' > bin/own-{folder} \
                     && cp bin/own-{folder} bin/rustup && chmod +x bin/* \
                     && ln -s '{}' bin/x && ln -s '{}' venv && ln -s '{}' hop && echo made",
                    at(&format!("lib/node_modules/{pkg}/dist/bin/cli.js")),
                    at(docs),
                    at("lib/node_modules/hop/dist/bin/cli.js"),
                ),
            );
            assert_eq!(made, "made");
        }
        let reads = |path: &str| run("work", &format!("cat '{}'", at(path))) == "secret";
        let secrets = ["a", "b", "hop"].map(|pkg| format!("lib/node_modules/{pkg}/data.txt"));
        let folders = ["docs-a", "docs-b", "rustup"].map(|folder| format!("{folder}/data.txt"));
        let read: Vec<_> = [secrets, folders]
            .concat()
            .into_iter()
            .filter(|path| reads(path))
            .collect();
        assert!(read.is_empty(), "read: {read:?}");
        assert_eq!(run("work", "own-work"), "own");
        return;
    }
    use std::os::unix::fs::{PermissionsExt, symlink};
    let root = Folder::new("written");
    let write = |path: &str, text: &str| {
        let path = root.0.join(path);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, text).unwrap();
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();
    };
    for pkg in ["a", "b", "hop"] {
        write(&format!("lib/node_modules/{pkg}/data.txt"), "secret");
        write(&format!("lib/node_modules/{pkg}/dist/bin/cli.js"), "");
    }
    for folder in ["docs-a", "docs-b", "rustup", "bin", "work", "other"] {
        write(&format!("{folder}/data.txt"), "secret");
    }
    // The user's own link, by way of one a command writes.
    symlink(root.0.join("other/hop"), root.0.join("bin/hop")).unwrap();
    let on_path = ["work/bin", "work/venv", "other/bin", "other/venv", "bin"];
    let path = on_path.map(|folder| root.0.join(folder).display().to_string());
    let path = format!("{}:/usr/bin:/bin", path.join(":"));
    let rustup = root.0.join("rustup");
    let variables = [
        ("CW_WRITTEN", root.0.as_os_str()),
        ("PATH", path.as_ref()),
        ("RUSTUP_HOME", rustup.as_os_str()),
    ];
    let status = as_server(NAME, &variables);
    assert!(status.success(), "what a command wrote lets another in");
}

/// What a command wrote in `other` stays refused on the server's `PATH` after
/// the user cleared the cache (`CW_GONE=cache`) or moved `other` within its
/// file system (`moved`): the mark is kept in the data folder. Run again as
/// the server with `XDG_CACHE_HOME` in the test's folder.
#[test]
fn a_teams_command_on_linux_is_let_into_nothing_written_after_a_cleared_cache_or_a_move() {
    const NAME: &str =
        "a_teams_command_on_linux_is_let_into_nothing_written_after_a_cleared_cache_or_a_move";
    if let Some(root) = std::env::var_os("CW_MARKS") {
        let root = std::path::PathBuf::from(root);
        let run = |folder: &str, command: &str| {
            let reach = cw_sandbox::Reach {
                network: false,
                programs: true,
                data: root.join("data"),
            };
            let time = Duration::from_secs(20);
            let stopped = AtomicBool::new(false);
            let ran =
                cw_sandbox::run_with(&root.join(folder), command, time, &stopped, reach).unwrap();
            ran.output.trim().to_string()
        };
        let docs = root.join("docs");
        // The chat's command (`run`), which marks its folder too.
        let made = format!(
            "mkdir bin && printf '#!/bin/sh\necho own' > bin/own-other \
             && chmod +x bin/own-other && ln -s '{}' venv && echo made",
            docs.display()
        );
        let time = Duration::from_secs(20);
        let (other, data) = (root.join("other"), root.join("data"));
        let made = cw_sandbox::run(&other, &data, &made, time, &AtomicBool::new(false));
        assert_eq!(made.unwrap().output.trim(), "made");
        match std::env::var("CW_GONE").unwrap().as_str() {
            "cache" => std::fs::remove_dir_all(root.join("cache/cardwave/commands")).unwrap(),
            _ => std::fs::rename(root.join("other"), root.join("moved")).unwrap(),
        }
        assert_ne!(run("work", "own-other"), "own", "its program ran");
        let secret = format!("cat '{}'", docs.join("data.txt").display());
        assert_ne!(run("work", &secret), "secret", "the secret was read");
        return;
    }
    use std::os::unix::fs::PermissionsExt;
    for gone in ["cache", "moved"] {
        let root = Folder::new(&format!("marks-{gone}"));
        for folder in ["work", "other", "data", "cache"] {
            std::fs::create_dir_all(root.0.join(folder)).unwrap();
        }
        let secret = root.0.join("docs/data.txt");
        std::fs::create_dir_all(secret.parent().unwrap()).unwrap();
        std::fs::write(&secret, "secret").unwrap();
        std::fs::set_permissions(&secret, std::fs::Permissions::from_mode(0o755)).unwrap();
        let on_path = ["other/bin", "other/venv", "moved/bin", "moved/venv"];
        let path = on_path.map(|folder| root.0.join(folder).display().to_string());
        let path = format!("{}:/usr/bin:/bin", path.join(":"));
        let cache = root.0.join("cache");
        let variables = [
            ("CW_MARKS", root.0.as_os_str()),
            ("CW_GONE", gone.as_ref()),
            ("PATH", path.as_ref()),
            ("XDG_CACHE_HOME", cache.as_os_str()),
        ];
        let status = as_server(NAME, &variables);
        assert!(
            status.success(),
            "what a command wrote lets another in ({gone})"
        );
    }
}

/// The server killed, a command's children end with it. The test runs itself
/// again as the server, with the folder named by `CW_SERVER_ENDS`.
#[test]
fn a_command_on_linux_ends_with_the_server() {
    const NAME: &str = "a_command_on_linux_ends_with_the_server";
    if let Some(folder) = std::env::var_os("CW_SERVER_ENDS") {
        let command = "sleep 1095 & echo $! > started; wait";
        // Ignored: this process is killed while it runs.
        // The parent's `<folder>-data`.
        let data =
            std::path::PathBuf::from(format!("{}-data", std::path::Path::new(&folder).display()));
        let _ = cw_sandbox::run(
            std::path::Path::new(&folder),
            &data,
            command,
            Duration::from_secs(60),
            &AtomicBool::new(false),
        );
        return;
    }
    let folder = Folder::new("server-ends");
    let _data = Folder::new("server-ends-data");
    let mut server = std::process::Command::new(std::env::current_exe().unwrap())
        .args([NAME, "--exact", "--test-threads=1"])
        .env("CW_SERVER_ENDS", &folder.0)
        .stdout(std::process::Stdio::null())
        .spawn()
        .unwrap();
    let started = folder.0.join("started");
    let began = std::time::Instant::now();
    while !started.exists() && began.elapsed() < Duration::from_secs(20) {
        std::thread::sleep(Duration::from_millis(100));
    }
    server.kill().unwrap();
    server.wait().unwrap();
    let pid = std::fs::read_to_string(&started).unwrap();
    // Alive while its stat is there and not a zombie's, which waits only for init.
    let alive = || {
        std::fs::read_to_string(format!("/proc/{}/stat", pid.trim())).is_ok_and(|stat| {
            !stat
                .rsplit(')')
                .next()
                .unwrap_or("")
                .trim_start()
                .starts_with('Z')
        })
    };
    let killed = std::time::Instant::now();
    while alive() && killed.elapsed() < Duration::from_secs(5) {
        std::thread::sleep(Duration::from_millis(100));
    }
    assert!(!alive(), "sleep {} outlived the server", pid.trim());
}

/// The user's manager refusing the command's scope (here: no `busctl` on the
/// server's `PATH`), the command is refused as unsafe, unrun, and the call
/// returns. The test runs itself again as the server, with `CW_NO_SCOPE` set.
#[test]
fn a_command_on_linux_whose_scope_is_refused_is_refused() {
    const NAME: &str = "a_command_on_linux_whose_scope_is_refused_is_refused";
    let folder = Folder::new("no-scope");
    let data = Folder::new("no-scope-data");
    if std::env::var_os("CW_NO_SCOPE").is_some() {
        let ran = cw_sandbox::run(
            &folder.0,
            &data.0,
            "echo ran > ran.txt",
            Duration::from_secs(20),
            &AtomicBool::new(false),
        );
        let error = format!("{:#}", ran.expect_err("the command ran without its scope"));
        assert!(error.contains("cannot run safely"), "{error}");
        assert!(!folder.0.join("ran.txt").exists(), "the command ran");
        return;
    }
    let status = as_server(
        NAME,
        &[("CW_NO_SCOPE", "1".as_ref()), ("PATH", folder.0.as_ref())],
    );
    assert!(status.success(), "refused wrongly");
}

/// A command refused for its missing sandbox fails with the one failure the
/// settings give for it (`Code::CommandsUnsafe`), not a text of its own.
#[test]
fn a_command_on_linux_without_its_sandbox_fails_as_commands_unsafe() {
    const NAME: &str = "a_command_on_linux_without_its_sandbox_fails_as_commands_unsafe";
    let folder = Folder::new("no-scope-code");
    let data = Folder::new("no-scope-code-data");
    if std::env::var_os("CW_NO_SCOPE").is_some() {
        let time = Duration::from_secs(20);
        let ran = cw_sandbox::run(
            &folder.0,
            &data.0,
            "echo ran",
            time,
            &AtomicBool::new(false),
        );
        let error = ran.expect_err("the command ran without its scope");
        let code = cw_core::coded(&error).map(|fail| fail.code);
        assert_eq!(code, Some(cw_core::Code::CommandsUnsafe), "{error:#}");
        return;
    }
    let status = as_server(
        NAME,
        &[("CW_NO_SCOPE", "1".as_ref()), ("PATH", folder.0.as_ref())],
    );
    assert!(status.success(), "not told as commands unsafe");
}

/// A session bus that is not the systemd manager's (`dbus-launch`'s,
/// `dbus-run-session`'s) named by `DBUS_SESSION_BUS_ADDRESS`, a command still
/// runs: its scope is asked of the manager's own bus. The test runs itself
/// again as the server, with `CW_OTHER_BUS` set.
#[test]
fn a_command_on_linux_runs_beside_another_session_bus() {
    const NAME: &str = "a_command_on_linux_runs_beside_another_session_bus";
    if std::env::var_os("CW_OTHER_BUS").is_some() {
        let folder = Folder::new("other-bus");
        let data = Folder::new("other-bus-data");
        let time = Duration::from_secs(20);
        let ran = cw_sandbox::run(
            &folder.0,
            &data.0,
            "echo ran",
            time,
            &AtomicBool::new(false),
        );
        let ran = ran.unwrap();
        assert_eq!(
            (ran.code, ran.output.trim()),
            (Some(0), "ran"),
            "{}",
            ran.output
        );
        return;
    }
    let bus = "unix:path=/nonexistent/cardwave-test/bus".as_ref();
    let status = as_server(
        NAME,
        &[
            ("CW_OTHER_BUS", "1".as_ref()),
            ("DBUS_SESSION_BUS_ADDRESS", bus),
        ],
    );
    assert!(status.success(), "the command did not run");
}

/// Runs test `name` of this binary again as the server with `variables` set;
/// its exit, which a hang past 30 s fails.
fn as_server(name: &str, variables: &[(&str, &std::ffi::OsStr)]) -> std::process::ExitStatus {
    let mut server = std::process::Command::new(std::env::current_exe().unwrap());
    server
        .args([name, "--exact", "--test-threads=1"])
        .stdout(std::process::Stdio::null());
    for (name, value) in variables {
        server.env(name, value);
    }
    let mut server = server.spawn().unwrap();
    let began = std::time::Instant::now();
    while began.elapsed() < Duration::from_secs(30) {
        if let Some(status) = server.try_wait().unwrap() {
            return status;
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    // Ignored: the test fails here whether or not the kill and wait succeed.
    let _ = server.kill();
    let _ = server.wait();
    panic!("the command hung");
}
