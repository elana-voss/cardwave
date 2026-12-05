//! The Linux sandbox's own tests, of what the server's HTTP-level tests
//! (`server/tests/sandbox_linux.rs`) cannot reach: a folder changed between
//! its open and the command's start. Each makes its folders in the system's
//! temporary folder and removes them.

use super::*;

/// The command's folder put aside and a link to another put in its place
/// after its open: the command still runs in, and writes only, the folder
/// that was opened.
#[test]
fn a_commands_folder_swapped_for_a_link_after_its_open_is_still_where_it_runs() {
    let root = std::env::temp_dir().join(format!("cw-opened-{}", std::process::id()));
    for folder in ["work/b", "other", "data"] {
        std::fs::create_dir_all(root.join(folder)).unwrap();
    }
    let root = root.canonicalize().unwrap();
    let opened = open(&root.join("work/b")).unwrap();
    std::fs::rename(root.join("work/b"), root.join("work/kept")).unwrap();
    std::os::unix::fs::symlink(root.join("other"), root.join("work/b")).unwrap();
    let reach = Reach {
        network: false,
        programs: false,
        data: root.join("data"),
    };
    let time = Duration::from_secs(20);
    let ran = run_opened(
        &opened,
        "touch made; pwd",
        time,
        &AtomicBool::new(false),
        reach,
    );
    let kept = root.join("work/kept");
    let made = (kept.join("made").exists(), root.join("other/made").exists());
    std::fs::remove_dir_all(&root).unwrap();
    std::fs::remove_dir_all(own_folders().unwrap().join(own_name(&kept))).unwrap();
    assert_eq!(ran.unwrap().output.trim(), kept.display().to_string());
    assert_eq!(
        made,
        (true, false),
        "made in the opened folder, not the link's"
    );
}

/// The command's folder removed after its open: refused as not there, no
/// mark or own folder made for the kernel's "(deleted)" name.
#[test]
fn a_commands_folder_removed_after_its_open_is_not_there() {
    let root = std::env::temp_dir().join(format!("cw-removed-{}", std::process::id()));
    for folder in ["work", "data"] {
        std::fs::create_dir_all(root.join(folder)).unwrap();
    }
    let opened = open(&root.join("work")).unwrap();
    std::fs::remove_dir(root.join("work")).unwrap();
    let reach = Reach {
        network: false,
        programs: false,
        data: root.join("data"),
    };
    let time = Duration::from_secs(20);
    let ran = run_opened(&opened, "true", time, &AtomicBool::new(false), reach);
    let marks = std::fs::read_dir(root.join("data/commands")).map_or(0, |marks| marks.count());
    std::fs::remove_dir_all(&root).unwrap();
    let error = ran.err().map(|error| error.to_string());
    assert_eq!(error.as_deref(), Some("the command's folder is not there"));
    assert_eq!(marks, 0, "no mark made");
}
