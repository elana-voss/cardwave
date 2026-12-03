//! On Linux, a database whose key the Secret Service may hold, started while
//! the service does not answer. Its own test program, as it sets the
//! environment: no session bus, and a config folder of its own.
#![cfg(target_os = "linux")]

use cw_key::{FILE_NAME, Place};

#[test]
fn a_database_whose_key_the_secret_service_does_not_hand_out_is_told_so() {
    let scratch = std::env::temp_dir().join(format!("cw-key-unreachable-{}", std::process::id()));
    let (config, data) = (scratch.join("config"), scratch.join("data"));
    // SAFETY: this program's one test, so no other thread reads the environment.
    unsafe {
        std::env::set_var("DBUS_SESSION_BUS_ADDRESS", "unix:path=/nonexistent/bus");
        std::env::set_var("XDG_CONFIG_HOME", &config);
    }
    std::fs::create_dir_all(&data).unwrap();
    std::fs::write(data.join(FILE_NAME), "").unwrap();
    let failure = Place::Store("cardwave-test-unreachable".into())
        .load_or_create(&data)
        .unwrap_err();
    assert_eq!(
        failure.to_string(),
        "cannot read the database key from the credential store"
    );
    assert!(!config.exists());
    std::fs::remove_dir_all(&scratch).unwrap();
}
