//! Windows' firewall by its COM objects: read (`reads`), and changed by the
//! program started with administrator rights (`let_in`). Traps: every
//! interface is dropped before its thread's COM is (`Com` is made first);
//! `INetFwRules::Remove` goes by name, and Windows names its prompt's rules
//! after the program, as another's may be: a rule is renamed, then removed.

use std::collections::HashSet;
use std::net::{IpAddr, Ipv4Addr};
use std::ops::RangeInclusive;

use anyhow::Context;
use windows::Win32::Foundation::{
    CloseHandle, ERROR_BUFFER_OVERFLOW, ERROR_CANCELLED, HANDLE, RPC_E_CHANGED_MODE, VARIANT_FALSE,
    VARIANT_TRUE, WAIT_OBJECT_0,
};
use windows::Win32::NetworkManagement::IpHelper::{
    GAA_FLAG_SKIP_ANYCAST, GAA_FLAG_SKIP_DNS_SERVER, GAA_FLAG_SKIP_MULTICAST, GetAdaptersAddresses,
    IP_ADAPTER_ADDRESSES_LH,
};
use windows::Win32::NetworkManagement::WindowsFirewall::{
    INetFwPolicy2, INetFwRule, INetFwRule3, NET_FW_ACTION_ALLOW, NET_FW_ACTION_BLOCK,
    NET_FW_MODIFY_STATE_GP_OVERRIDE, NET_FW_PROFILE_TYPE2, NET_FW_PROFILE2_ALL, NET_FW_RULE_DIR_IN,
    NetFwPolicy2, NetFwRule,
};
use windows::Win32::Networking::NetworkListManager::{
    INetworkListManager, NLM_NETWORK_CATEGORY_DOMAIN_AUTHENTICATED, NLM_NETWORK_CATEGORY_PRIVATE,
    NetworkListManager,
};
use windows::Win32::Networking::WinSock::{AF_INET, SOCKADDR_IN};
use windows::Win32::System::Com::{
    CLSCTX_ALL, COINIT, COINIT_APARTMENTTHREADED, COINIT_DISABLE_OLE1DDE, COINIT_MULTITHREADED,
    CoCreateInstance, CoInitializeEx, CoUninitialize, IDispatch,
};
use windows::Win32::System::Ole::IEnumVARIANT;
use windows::Win32::System::Threading::{GetExitCodeProcess, WaitForSingleObject};
use windows::Win32::System::Variant::{VARIANT, VT_DISPATCH, VT_EMPTY};
use windows::Win32::UI::Shell::{
    SEE_MASK_NOASYNC, SEE_MASK_NOCLOSEPROCESS, SHELLEXECUTEINFOW, ShellExecuteExW,
};
use windows::Win32::UI::WindowsAndMessaging::SW_HIDE;
use windows::core::{BSTR, HSTRING, Interface, PCWSTR, w};

use super::rules::{ANY_PROTOCOL, NAME, Profile, Rule, TCP, every, made, shut};
use super::{ALLOW, Door, Firewall};

const UDP: i32 = 17;
/// How long the program started with administrator rights may take, in milliseconds.
const LIMIT: u32 = 60_000;

pub(super) struct WindowsFirewall;

impl Firewall for WindowsFirewall {
    fn blocks(&self, doors: &[Door], port: u16) -> bool {
        reads(doors, port).unwrap_or_else(|failure| {
            tracing::warn!("Windows Firewall could not be read: {failure:#}");
            false
        })
    }

    fn allow(&self) -> anyhow::Result<bool> {
        let _com = Com::start(COINIT_APARTMENTTHREADED | COINIT_DISABLE_OLE1DDE)?;
        let file = HSTRING::from(std::env::current_exe()?.as_path());
        let parameters = HSTRING::from(ALLOW);
        let mut run = SHELLEXECUTEINFOW {
            cbSize: size_of::<SHELLEXECUTEINFOW>() as u32,
            fMask: SEE_MASK_NOCLOSEPROCESS | SEE_MASK_NOASYNC,
            lpVerb: w!("runas"),
            lpFile: PCWSTR(file.as_ptr()),
            lpParameters: PCWSTR(parameters.as_ptr()),
            nShow: SW_HIDE.0,
            ..Default::default()
        };
        // SAFETY: `run` names its own size, and its texts outlive the call.
        if let Err(failure) = unsafe { ShellExecuteExW(&mut run) } {
            if failure.code() == ERROR_CANCELLED.to_hresult() {
                return Ok(false);
            }
            return Err(failure).context("Windows could not ask for your permission");
        }
        match Process(run.hProcess).ended()? {
            0 => {}
            // The state read anew says it is still blocked.
            code => tracing::warn!("Windows Firewall was not changed: exit code {code}"),
        }
        Ok(true)
    }
}

/// A process started, its handle closed at the end.
struct Process(HANDLE);

impl Process {
    /// Its exit code, once it ended.
    fn ended(&self) -> anyhow::Result<u32> {
        let mut code = 0;
        // SAFETY: the handle is open until `self` is dropped.
        unsafe {
            anyhow::ensure!(
                WaitForSingleObject(self.0, LIMIT) == WAIT_OBJECT_0,
                "Windows Firewall was not changed in time"
            );
            GetExitCodeProcess(self.0, &mut code)?;
        }
        Ok(code)
    }
}

impl Drop for Process {
    fn drop(&mut self) {
        // SAFETY: opened by `ShellExecuteExW` and closed here alone. A close that fails leaves nothing to do.
        let _ = unsafe { CloseHandle(self.0) };
    }
}

/// This thread's COM, until it is dropped.
struct Com {
    /// Whether it was begun here.
    begun: bool,
}

impl Com {
    fn start(kind: COINIT) -> anyhow::Result<Self> {
        // SAFETY: undone once, by `drop`, on this thread (a `Com` is a local variable).
        let answer = unsafe { CoInitializeEx(None, kind) };
        // A pool's thread another work began COM on, of the other kind (cw-faces' winml.rs): it is up all the same.
        if answer == RPC_E_CHANGED_MODE {
            return Ok(Self { begun: false });
        }
        answer.ok()?;
        Ok(Self { begun: true })
    }
}

impl Drop for Com {
    fn drop(&mut self) {
        if self.begun {
            // SAFETY: `start` started it on this thread.
            unsafe { CoUninitialize() };
        }
    }
}

/// This program's path, as it is compared with the rules'.
fn own_path() -> anyhow::Result<String> {
    Ok(lowered(&std::env::current_exe()?.to_string_lossy()))
}

fn lowered(path: &str) -> String {
    path.to_lowercase()
}

/// Whether one of `doors` is shut at `port`, by the rules and profiles read now.
fn reads(doors: &[Door], port: u16) -> anyhow::Result<bool> {
    let _com = Com::start(COINIT_MULTITHREADED)?;
    let policy = policy()?;
    let own = own_path()?;
    let rules = inbound(&policy)?
        .iter()
        .filter_map(|rule| read(rule, &own).transpose())
        .collect::<windows::core::Result<Vec<Rule>>>()?;
    // SAFETY: a call of a live interface.
    let overridden = unsafe { policy.LocalPolicyModifyState() }? == NET_FW_MODIFY_STATE_GP_OVERRIDE;
    for door in doors {
        if let Some(bit) = category(door.at)?
            && shut(*door, port, &profile(&policy, bit)?, &rules, overridden)
        {
            return Ok(true);
        }
    }
    Ok(false)
}

fn policy() -> windows::core::Result<INetFwPolicy2> {
    // SAFETY: the callers have COM up on this thread.
    unsafe { CoCreateInstance(&NetFwPolicy2, None, CLSCTX_ALL) }
}

fn profile(policy: &INetFwPolicy2, bit: i32) -> windows::core::Result<Profile> {
    let of = NET_FW_PROFILE_TYPE2(bit);
    // SAFETY: calls of a live interface with values alone.
    unsafe {
        Ok(Profile {
            bit,
            on: policy.get_FirewallEnabled(of)?.as_bool(),
            all_blocked: policy.get_BlockAllInboundTraffic(of)?.as_bool(),
            allows_unnamed: policy.get_DefaultInboundAction(of)? == NET_FW_ACTION_ALLOW,
        })
    }
}

/// The enabled inbound rules.
fn inbound(policy: &INetFwPolicy2) -> windows::core::Result<Vec<INetFwRule>> {
    let mut found = Vec::new();
    // SAFETY: calls of live interfaces; what `Next` writes is dropped by `VARIANT`.
    unsafe {
        let each: IEnumVARIANT = policy.Rules()?._NewEnum()?.cast()?;
        loop {
            let mut next = [VARIANT::default()];
            let mut got = 0;
            each.Next(&mut next, &mut got).ok()?;
            if got == 0 {
                return Ok(found);
            }
            let Some(rule) = dispatch(&next[0]) else {
                continue;
            };
            let rule: INetFwRule = rule.cast()?;
            if rule.Direction()? == NET_FW_RULE_DIR_IN && rule.Enabled()?.as_bool() {
                found.push(rule);
            }
        }
    }
}

fn dispatch(value: &VARIANT) -> Option<IDispatch> {
    // SAFETY: the union's field is read as what `vt` says it holds.
    unsafe {
        let inner = &value.Anonymous.Anonymous;
        match inner.vt == VT_DISPATCH {
            true => (*inner.Anonymous.pdispVal).clone(),
            false => None,
        }
    }
}

/// What `rule` says of this program (`own`, its path) at TCP; none where it is another's, or says less than it seems:
/// of a service, a store app, some interfaces or a secure connection.
fn read(rule: &INetFwRule, own: &str) -> windows::core::Result<Option<Rule>> {
    // SAFETY: calls of a live interface; a text given back is owned.
    unsafe {
        // A text a rule has none of may be answered as a failure: the same as empty.
        let program = rule.ApplicationName().unwrap_or_default().to_string();
        let is_own = lowered(&program) == own;
        let protocol = rule.Protocol()?;
        if !(is_own || program.is_empty()) || !matches!(protocol, TCP | ANY_PROTOCOL) {
            return Ok(None);
        }
        let allows = rule.Action()? == NET_FW_ACTION_ALLOW;
        let kinds = rule.InterfaceTypes().unwrap_or_default().to_string();
        let some_interfaces = !matches!(kinds.to_lowercase().as_str(), "" | "all")
            || rule.Interfaces()?.Anonymous.Anonymous.vt != VT_EMPTY;
        let of_service = !rule.ServiceName().unwrap_or_default().is_empty();
        let narrowed = rule.cast::<INetFwRule3>().is_ok_and(|rule| {
            !rule.LocalAppPackageId().unwrap_or_default().is_empty()
                || (allows && rule.SecureFlags().unwrap_or_default() != 0)
        });
        // Only a rule of a protocol with ports has any.
        let (ports, from_ports) = match protocol {
            TCP => (
                rule.LocalPorts()?.to_string(),
                rule.RemotePorts()?.to_string(),
            ),
            _ => Default::default(),
        };
        if of_service || narrowed || (!allows && some_interfaces) || !every(&from_ports) {
            return Ok(None);
        }
        Ok(Some(Rule {
            allows,
            own: is_own,
            profiles: rule.Profiles()?,
            protocol,
            ports,
            local: rule.LocalAddresses()?.to_string(),
            remote: rule.RemoteAddresses()?.to_string(),
        }))
    }
}

/// The profile of the network this computer has the address `at` in; none where it is not told.
fn category(at: IpAddr) -> anyhow::Result<Option<i32>> {
    let IpAddr::V4(at) = at else {
        return Ok(None);
    };
    let Some(adapter) = adapter(at)? else {
        return Ok(None);
    };
    // SAFETY: the callers have COM up on this thread; calls of live interfaces.
    unsafe {
        let networks: INetworkListManager =
            CoCreateInstance(&NetworkListManager, None, CLSCTX_ALL)?;
        let each = networks.GetNetworkConnections()?;
        loop {
            let mut next = [None];
            let mut got = 0;
            each.Next(&mut next, Some(&mut got))?;
            let Some(connection) = next[0].take().filter(|_| got == 1) else {
                return Ok(None);
            };
            if !format!("{:?}", connection.GetAdapterId()?).eq_ignore_ascii_case(&adapter) {
                continue;
            }
            return Ok(Some(match connection.GetNetwork()?.GetCategory()? {
                NLM_NETWORK_CATEGORY_DOMAIN_AUTHENTICATED => 1,
                NLM_NETWORK_CATEGORY_PRIVATE => 2,
                _ => 4,
            }));
        }
    }
}

/// The identifier, without its braces, of the adapter that has the address `at`.
fn adapter(at: Ipv4Addr) -> anyhow::Result<Option<String>> {
    let flags = GAA_FLAG_SKIP_ANYCAST | GAA_FLAG_SKIP_MULTICAST | GAA_FLAG_SKIP_DNS_SERVER;
    let mut bytes = 32 * 1024u32;
    // Of 8 bytes each, as the records are aligned; asked again where more came up meanwhile.
    let mut room: Vec<u64> = Vec::new();
    for _ in 0..3 {
        room.resize(bytes.div_ceil(8) as usize, 0);
        let first = room.as_mut_ptr().cast::<IP_ADAPTER_ADDRESSES_LH>();
        // SAFETY: `room` holds `bytes` bytes.
        let code =
            unsafe { GetAdaptersAddresses(AF_INET.0.into(), flags, None, Some(first), &mut bytes) };
        if code == ERROR_BUFFER_OVERFLOW.0 {
            continue;
        }
        anyhow::ensure!(
            code == 0,
            "the network adapters were not told: error {code}"
        );
        // SAFETY: Windows wrote a list of records into `room`, which lives on; its pointers are null or lead into
        // it, and the addresses asked for are IPv4's.
        unsafe {
            let mut next = first.cast_const();
            while let Some(one) = next.as_ref() {
                let mut unicast = one.FirstUnicastAddress.cast_const();
                while let Some(address) = unicast.as_ref() {
                    if let Some(socket) = address.Address.lpSockaddr.cast::<SOCKADDR_IN>().as_ref()
                        && Ipv4Addr::from(socket.sin_addr.S_un.S_addr.to_ne_bytes()) == at
                    {
                        let name = one.AdapterName.to_string()?;
                        return Ok(Some(name.trim_matches(['{', '}']).to_owned()));
                    }
                    unicast = address.Next;
                }
                next = one.Next;
            }
        }
        return Ok(None);
    }
    anyhow::bail!("the network adapters were not told: too many")
}

/// Lets devices of this computer's own network, and Tailscale's where it is up, reach this program at `ports`: the
/// block rules of its path removed, as they win over an allow rule, and the rules `made` says put in the older ones'
/// place: those renamed, the new ones added, the old ones removed last, so that a failure takes no way in away, and
/// the next press finds what is left. Needs administrator rights.
pub(super) fn let_in(ports: &RangeInclusive<u16>) -> anyhow::Result<()> {
    let _com = Com::start(COINIT_MULTITHREADED)?;
    let policy = policy()?;
    let program = std::env::current_exe()?;
    let own = own_path()?;
    let ports = format!("{}-{}", ports.start(), ports.end());
    // SAFETY: COM is up on this thread until the end; calls of live interfaces.
    unsafe {
        let rules = policy.Rules()?;
        // Collected before any is changed: the list read is the one written.
        let mut old = Vec::new();
        let mut names = HashSet::new();
        for rule in inbound(&policy)? {
            names.insert(rule.Name()?.to_string());
            if is_old(&rule, &own, &ports)? {
                old.push(rule);
            }
        }
        let free = (0..)
            .map(|number| format!("{NAME}-removed-{}-{number}", std::process::id()))
            .filter(|name| !names.contains(name));
        let mut renamed = Vec::new();
        for (rule, name) in old.into_iter().zip(free) {
            let name = BSTR::from(name);
            rule.SetName(&name)?;
            renamed.push(name);
        }
        for made in made(crate::net::in_tailscale()) {
            let rule: INetFwRule = CoCreateInstance(&NetFwRule, None, CLSCTX_ALL)?;
            rule.SetName(&BSTR::from(made.name))?;
            rule.SetApplicationName(&BSTR::from(program.to_string_lossy().as_ref()))?;
            // The ports are of the protocol, so it goes first.
            rule.SetProtocol(TCP)?;
            rule.SetLocalPorts(&BSTR::from(ports.as_str()))?;
            rule.SetLocalAddresses(&BSTR::from(made.local))?;
            rule.SetRemoteAddresses(&BSTR::from(made.remote))?;
            rule.SetDirection(NET_FW_RULE_DIR_IN)?;
            rule.SetProfiles(NET_FW_PROFILE2_ALL.0)?;
            rule.SetAction(NET_FW_ACTION_ALLOW)?;
            rule.SetEdgeTraversal(VARIANT_FALSE)?;
            rule.SetEnabled(VARIANT_TRUE)?;
            rules.Add(&rule)?;
        }
        for name in renamed {
            rules.Remove(&name)?;
        }
    }
    Ok(())
}

/// Whether `rule` gives way to those `let_in` makes: a block rule of this program, or an older one of its making
/// (its name begins with `NAME`, also where a run that failed renamed it).
fn is_old(rule: &INetFwRule, own: &str, ports: &str) -> windows::core::Result<bool> {
    // SAFETY: calls of a live interface.
    unsafe {
        let protocol = rule.Protocol()?;
        let program = rule.ApplicationName().unwrap_or_default().to_string();
        if lowered(&program) != own || !matches!(protocol, TCP | UDP) {
            return Ok(false);
        }
        Ok(rule.Action()? == NET_FW_ACTION_BLOCK
            || (protocol == TCP
                && rule.Name()?.to_string().starts_with(NAME)
                && rule.LocalPorts()? == ports))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn com_is_taken_as_another_work_left_it_on_the_thread() {
        let first = Com::start(COINIT_MULTITHREADED).unwrap();
        let second = Com::start(COINIT_APARTMENTTHREADED).unwrap();
        assert!(first.begun && !second.begun);
    }

    #[test]
    fn a_variant_frees_what_it_holds() {
        assert!(std::mem::needs_drop::<VARIANT>());
    }
}
