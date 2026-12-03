//! What the rules of Windows' firewall mean: whether they shut a door
//! (`shut`), and those the permission makes (`made`). Only on Windows, whose
//! rules `windows.rs` reads, and in the tests of every system.

use std::net::{IpAddr, Ipv4Addr};

use super::Door;

/// An inbound rule in force, of this program or of every program, as Windows writes it.
#[derive(Clone, Debug)]
pub(super) struct Rule {
    pub(super) allows: bool,
    /// Whether it names this program.
    pub(super) own: bool,
    /// The profiles it holds on: 1 domain, 2 private, 4 public.
    pub(super) profiles: i32,
    /// [`TCP`], 17 UDP, [`ANY_PROTOCOL`].
    pub(super) protocol: i32,
    /// "", "*" or "8477-8496,80".
    pub(super) ports: String,
    /// The addresses of this computer, and of the devices, it holds for: "", "*" or "LocalSubnet,100.64.0.0/10".
    pub(super) local: String,
    pub(super) remote: String,
}

/// The rule's name in Windows' list; that of Tailscale's begins with it.
pub(super) const NAME: &str = "Cardwave";

/// A rule the permission makes: the addresses of this computer, and of the devices, it lets in.
pub(super) struct Made {
    pub(super) name: String,
    pub(super) local: String,
    pub(super) remote: &'static str,
}

/// The rules the permission makes: for this computer's own network, and where it has the address `tailscale`, for
/// Tailscale's devices at that address alone, as other networks use their range too.
pub(super) fn made(tailscale: Option<IpAddr>) -> Vec<Made> {
    let home = Made {
        name: NAME.into(),
        local: "*".into(),
        remote: "LocalSubnet",
    };
    let anywhere = tailscale.map(|at| Made {
        name: format!("{NAME} (Tailscale)"),
        local: at.to_string(),
        remote: "100.64.0.0/10",
    });
    std::iter::once(home).chain(anywhere).collect()
}

pub(super) const TCP: i32 = 6;
pub(super) const ANY_PROTOCOL: i32 = 256;

/// The profile a door's network has.
#[derive(Clone, Debug)]
pub(super) struct Profile {
    pub(super) bit: i32,
    pub(super) on: bool,
    /// "Blocks all incoming connections", the allowed too.
    pub(super) all_blocked: bool,
    /// Whether what no rule names is let in.
    pub(super) allows_unnamed: bool,
}

/// Whether `door` is shut at `port`. Where a group policy keeps local rules from taking effect (`overridden`), this
/// program's own allow rules do not count.
pub(super) fn shut(
    door: Door,
    port: u16,
    profile: &Profile,
    rules: &[Rule],
    overridden: bool,
) -> bool {
    if !profile.on {
        return false;
    }
    if profile.all_blocked {
        return true;
    }
    let holds = |rule: &&Rule| {
        rule.profiles & profile.bit != 0
            && matches!(rule.protocol, TCP | ANY_PROTOCOL)
            && has_port(&rule.ports, port)
            && covers(&rule.local, door, false)
            && covers(&rule.remote, door, true)
    };
    if rules.iter().filter(holds).any(|rule| !rule.allows) {
        return true;
    }
    let mut holding = rules.iter().filter(holds);
    !profile.allows_unnamed && !holding.any(|rule| rule.allows && !(overridden && rule.own))
}

/// Whether a rule's `ports` hold `port`.
fn has_port(ports: &str, port: u16) -> bool {
    every(ports)
        || ports.split(',').any(|part| match part.split_once('-') {
            Some((from, to)) => match (from.trim().parse::<u16>(), to.trim().parse::<u16>()) {
                (Ok(from), Ok(to)) => (from..=to).contains(&port),
                _ => false,
            },
            None => part.trim().parse() == Ok(port),
        })
}

/// Whether a rule's `addresses` hold `door`'s own, or its devices' (`devices`), told by its own address, which is in
/// their range.
fn covers(addresses: &str, door: Door, devices: bool) -> bool {
    every(addresses)
        || addresses.split(',').any(|part| {
            let part = part.trim();
            // Also "LocalSubnet4", the same of IPv4 alone.
            match (part.to_lowercase().as_str(), door.at) {
                ("localsubnet" | "localsubnet4", _) => devices && door.subnet,
                (_, IpAddr::V4(at)) => in_range(part, at),
                (_, IpAddr::V6(_)) => false,
            }
        })
}

/// Whether `range` ("a", "a/24", "a/255.255.255.0" or "a-b") holds `at`.
fn in_range(range: &str, at: Ipv4Addr) -> bool {
    let number = |text: &str| text.trim().parse::<Ipv4Addr>().ok().map(u32::from);
    let at = u32::from(at);
    if let Some((from, to)) = range.split_once('-') {
        return matches!((number(from), number(to)), (Some(from), Some(to)) if (from..=to).contains(&at));
    }
    let Some((net, mask)) = range.split_once('/') else {
        return number(range) == Some(at);
    };
    let mask = match mask.trim().parse::<u32>() {
        Ok(length) => 32u32
            .checked_sub(length)
            .map(|rest| u32::MAX.checked_shl(rest).unwrap_or(0)),
        Err(_) => number(mask),
    };
    matches!((number(net), mask), (Some(net), Some(mask)) if net & mask == at & mask)
}

pub(super) fn every(list: &str) -> bool {
    matches!(list.trim(), "" | "*")
}

#[cfg(test)]
mod tests {
    use super::*;

    const HOME: Door = Door {
        at: IpAddr::V4(Ipv4Addr::new(192, 168, 1, 20)),
        subnet: true,
    };
    const TAILSCALE: Door = Door {
        at: IpAddr::V4(Ipv4Addr::new(100, 101, 2, 3)),
        subnet: false,
    };
    const PUBLIC: Profile = Profile {
        bit: 4,
        on: true,
        all_blocked: false,
        allows_unnamed: false,
    };

    fn rule(allows: bool) -> Rule {
        Rule {
            allows,
            own: true,
            profiles: i32::MAX,
            protocol: TCP,
            ports: "8477-8496".into(),
            local: "*".into(),
            remote: "LocalSubnet,100.64.0.0/255.192.0.0".into(),
        }
    }

    #[test]
    fn a_door_is_shut_where_no_rule_allows_it_or_one_blocks_it() {
        let shut_by = |rules: &[Rule]| shut(HOME, 8480, &PUBLIC, rules, false);
        assert!(shut_by(&[]));
        assert!(!shut_by(&[rule(true)]));
        assert!(shut_by(&[rule(true), rule(false)]));
        let private = Rule {
            profiles: 2,
            ..rule(true)
        };
        assert!(shut_by(&[private]));
        let udp = Rule {
            protocol: 17,
            ..rule(false)
        };
        assert!(!shut_by(&[rule(true), udp]));
        // A group policy keeps this program's own allow rule from taking effect, not one of every program.
        let of_every = Rule {
            own: false,
            ..rule(true)
        };
        assert!(shut(HOME, 8480, &PUBLIC, &[rule(true)], true));
        assert!(!shut(HOME, 8480, &PUBLIC, &[of_every], true));
        let off = Profile {
            on: false,
            ..PUBLIC
        };
        assert!(!shut(HOME, 8480, &off, &[rule(false)], false));
        let all = Profile {
            all_blocked: true,
            ..PUBLIC
        };
        assert!(shut(HOME, 8480, &all, &[rule(true)], false));
        let open = Profile {
            allows_unnamed: true,
            ..PUBLIC
        };
        assert!(!shut(HOME, 8480, &open, &[], false));
        assert!(shut(HOME, 8480, &open, &[rule(false)], false));
    }

    #[test]
    fn the_permission_lets_in_the_home_network_and_tailscales_devices_alone() {
        let shut_after = |door: Door, tailscale: Option<IpAddr>| {
            let rules: Vec<Rule> = made(tailscale)
                .into_iter()
                .map(|made| Rule {
                    local: made.local,
                    remote: made.remote.into(),
                    ..rule(true)
                })
                .collect();
            shut(door, 8477, &PUBLIC, &rules, false)
        };
        assert!(made(None).iter().all(|rule| rule.name.starts_with(NAME)));
        assert!(!shut_after(HOME, None));
        assert!(shut_after(TAILSCALE, None));
        assert!(!shut_after(HOME, Some(TAILSCALE.at)));
        assert!(!shut_after(TAILSCALE, Some(TAILSCALE.at)));
        // Another network that gives out addresses of Tailscale's range.
        let hotspot = Door {
            at: IpAddr::V4(Ipv4Addr::new(100, 80, 0, 9)),
            subnet: false,
        };
        assert!(shut_after(hotspot, Some(TAILSCALE.at)));
    }

    #[test]
    fn a_rule_holds_for_its_ports_and_addresses_alone() {
        assert!(!shut(TAILSCALE, 8477, &PUBLIC, &[rule(true)], false));
        let home = Rule {
            remote: "LocalSubnet".into(),
            ..rule(true)
        };
        assert!(shut(TAILSCALE, 8477, &PUBLIC, &[home], false));
        for (ports, port, held) in [
            ("*", 1, true),
            ("80, 8477-8496", 8496, true),
            ("80,8477-8496", 8497, false),
            ("RPC", 8477, false),
        ] {
            assert_eq!(has_port(ports, port), held, "{ports}");
        }
        for (range, held) in [
            ("", true),
            ("localsubnet", true),
            ("192.168.1.0/24", true),
            ("192.168.2.0/24", false),
            ("192.168.0.0/255.255.0.0", true),
            ("192.168.1.1-192.168.1.30", true),
            ("10.0.0.1,192.168.1.20", true),
            ("0.0.0.0/0", true),
            ("192.168.1.0/33", false),
            ("fe80::/10", false),
            ("DNS", false),
        ] {
            assert_eq!(covers(range, HOME, true), held, "{range}");
        }
        assert!(!covers("LocalSubnet", HOME, false));
    }
}
