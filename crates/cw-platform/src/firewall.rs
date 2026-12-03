//! Whether Windows' firewall blocks the devices that open Cardwave, read
//! without administrator rights, and the one permission that lets them in
//! (the wrapper of `windows` here is `firewall/windows.rs`). What the rules
//! read mean is decided in `firewall/rules.rs`. Cardwave is started again with
//! [`ALLOW`] and administrator rights, which [`elevated`] answers: it reads
//! nothing else of the command line, nor of the user's profile.
//! A miss is better than a false alarm: where a rule or the network cannot be
//! told, nothing is blocked. Traps: a block rule wins over every allow rule;
//! each network adapter has a profile of its own, several active at once.
//! Never on Linux, nor in a debug build, whose program Windows' own prompt may
//! have answered for another of its builds.

use std::net::IpAddr;
use std::ops::RangeInclusive;
use std::sync::Arc;

#[cfg(any(windows, test))]
mod rules;
#[cfg(windows)]
mod windows;

/// The argument the program is started again with, with administrator rights.
const ALLOW: &str = "--allow-in-firewall";

/// The firewall as the server asks it; a test's own is a stand-in.
pub trait Firewall: Send + Sync {
    /// Whether devices that come by one of `doors` are blocked at `port`; false where it cannot be told.
    fn blocks(&self, doors: &[Door], port: u16) -> bool;
    /// Asks the user's permission and lets them in; false where the user declined.
    fn allow(&self) -> anyhow::Result<bool>;
}

/// An address of this computer devices come by.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Door {
    pub at: IpAddr,
    /// Whether they are in its own network: the home network's, not Tailscale's.
    pub subnet: bool,
}

/// This computer's firewall, where Cardwave can tell of it.
pub fn of_this_computer() -> Option<Arc<dyn Firewall>> {
    #[cfg(windows)]
    if !cfg!(debug_assertions) {
        return Some(Arc::new(windows::WindowsFirewall));
    }
    None
}

/// What the program was started for by [`ALLOW`], done: devices let in at `ports`. Its exit code, or none where it
/// was started for anything else.
pub fn elevated(ports: RangeInclusive<u16>) -> Option<i32> {
    if !std::env::args_os().skip(1).eq([ALLOW]) || cfg!(debug_assertions) {
        return None;
    }
    #[cfg(windows)]
    return Some(i32::from(windows::let_in(&ports).is_err()));
    #[cfg(not(windows))]
    {
        let _ = ports; // nothing to let in where there is no Windows Firewall
        None
    }
}
