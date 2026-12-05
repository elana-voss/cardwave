//! The tests of lib.rs on Windows: a command's lines, its output's limit,
//! which commands read the drive. The sandbox's own are in `windows/tests.rs`.

use crate::OUTPUT_LIMIT;
use crate::keep;
use crate::reads_drive;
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
        std::path::Path::new(""),
        "echo one\r\necho two",
        Duration::from_secs(20),
        &AtomicBool::new(false),
    );
    let _ = std::fs::remove_dir_all(&folder);
    let failure = ran.map(|ran| ran.output).unwrap_err().to_string();
    assert!(failure.contains("&&"), "{failure}");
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
