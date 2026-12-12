//! A client of `cw_platform::http` made on a Linux computer whose system has no
//! CA certificates: the server makes its clients at start, so it must start
//! there too (each HTTPS request then fails, saying why). `SSL_CERT_FILE`
//! naming an empty file stands in for such a system, as rustls-native-certs
//! then reads that file alone. A test binary of its own, as it sets the
//! process's environment; Linux only, where the roots are read from files.
#![cfg(target_os = "linux")]

use cw_platform::http::{Make, client};

#[test]
fn a_client_is_made_on_a_system_without_ca_certificates() {
    // SAFETY: the one test of this binary, set before any thread reads the
    // environment.
    unsafe {
        std::env::set_var("SSL_CERT_FILE", "/dev/null");
        std::env::remove_var("SSL_CERT_DIR");
    }
    assert!(client(Make::default()).is_ok());
}
