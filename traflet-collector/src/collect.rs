//! Turns raw kernel rows into samples, using what is known about the host.

use crate::account::{Iface, Sample};
use crate::appkey::app_key;
use traflet_common::{Key, PRIVATE_PEER, Value};
use std::collections::HashMap;

#[derive(Clone, Debug, Default)]
pub struct Group {
    pub path: String,
    /// File name of the program running in it, when the label alone is not enough.
    pub program: String,
    /// The group's processes are in their own network namespace.
    pub own_netns: bool,
}

/// `ARPHRD_NONE`, the type of tun and WireGuard interfaces.
const ARPHRD_NONE: u32 = 65534;

/// Classifies one of the host's interfaces.
pub fn host_iface(name: &str, kind: u32) -> Iface {
    // Container and VM bridges only carry traffic that stays on this machine,
    // or that is counted again elsewhere (for example through docker-proxy).
    const LOCAL: &[&str] = &["docker", "br-", "veth", "virbr", "podman", "cni"];
    if name == "lo" || LOCAL.iter().any(|prefix| name.starts_with(prefix)) {
        Iface::Loopback
    } else if kind == ARPHRD_NONE {
        Iface::Tunnel
    } else {
        Iface::Physical
    }
}

pub fn samples(
    rows: &[(Key, Value)],
    groups: &HashMap<u64, Group>,
    interfaces: &HashMap<u32, Iface>,
    processes: &HashMap<u32, String>,
) -> Vec<Sample> {
    let unknown = Group::default();
    rows.iter()
        .map(|&(key, total)| {
            let group = groups.get(&key.cgroup_id).unwrap_or(&unknown);
            let thread = String::from_utf8_lossy(&key.comm);
            let program = processes.get(&key.tgid).map_or_else(|| thread.trim_end_matches('\0'), String::as_str);
            let app = app_key(&group.path, program, &group.program);
            // Only containers: browser sandboxes have namespaces of their own too.
            let iface = if !(group.own_netns && app == "containers") {
                interfaces.get(&key.ifindex).copied().unwrap_or(Iface::Physical)
            } else if key.ifindex == 1 || key.flags & PRIVATE_PEER != 0 {
                // Interface 1 is always a namespace's own loopback.
                Iface::Loopback
            } else {
                Iface::Physical
            };
            Sample {
                key,
                app,
                total,
                iface,
                vpn_carrier: group.path.ends_with("/warp-svc.service"),
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(cgroup_id: u64, ifindex: u32, flags: u32) -> (Key, Value) {
        (Key { cgroup_id, ifindex, flags, comm: [0; 16], tgid: 0, _pad: 0 }, Value { rx: 10, tx: 1 })
    }

    fn groups() -> HashMap<u64, Group> {
        [
            (1, "/system.slice/docker-ab.scope", true),
            (2, "/system.slice/warp-svc.service", false),
            (3, "/system.slice/sshd.service", false),
        ]
        .into_iter()
        .map(|(id, path, own_netns)| (id, Group { path: path.into(), own_netns, ..Group::default() }))
        .collect()
    }

    fn run(rows: &[(Key, Value)]) -> Vec<(String, Iface, bool)> {
        let interfaces = [(1, Iface::Loopback), (2, Iface::Physical), (7, Iface::Tunnel)].into();
        samples(rows, &groups(), &interfaces, &HashMap::new())
            .into_iter()
            .map(|s| (s.app, s.iface, s.vpn_carrier))
            .collect()
    }

    #[test]
    fn bridges_count_as_local_and_tun_as_tunnel() {
        assert_eq!(host_iface("lo", 772), Iface::Loopback);
        for bridge in ["docker0", "br-1a2b", "veth9f", "virbr0", "podman1"] {
            assert_eq!(host_iface(bridge, 1), Iface::Loopback, "{bridge}");
        }
        assert_eq!(host_iface("CloudflareWARP", 65534), Iface::Tunnel);
        assert_eq!(host_iface("wlp3s0", 1), Iface::Physical);
        assert_eq!(host_iface("br0", 1), Iface::Physical);
    }

    #[test]
    fn host_groups_use_the_host_interface() {
        assert_eq!(
            run(&[row(2, 2, 0), row(3, 7, PRIVATE_PEER)]),
            [("system".into(), Iface::Physical, true), ("system".into(), Iface::Tunnel, false)]
        );
    }

    #[test]
    fn container_interface_numbers_are_its_own() {
        // 7 is the host's tunnel, but inside the container it means nothing.
        assert_eq!(run(&[row(1, 7, 0)]), [("containers".into(), Iface::Physical, false)]);
        assert_eq!(run(&[row(1, 1, 0)]), [("containers".into(), Iface::Loopback, false)]);
    }

    #[test]
    fn container_traffic_to_private_addresses_is_local() {
        assert_eq!(run(&[row(1, 2, PRIVATE_PEER)]), [("containers".into(), Iface::Loopback, false)]);
    }

    #[test]
    fn only_containers_get_their_own_interface_rules() {
        // Browser sandboxes also use separate network namespaces.
        let groups = [(5, Group { path: "/user.slice/app-helium@1.service".into(), own_netns: true, ..Group::default() })].into();
        let interfaces = [(7, Iface::Tunnel)].into();
        let got = samples(&[row(5, 7, PRIVATE_PEER)], &groups, &interfaces, &HashMap::new());
        assert_eq!(got[0].iface, Iface::Tunnel);
    }

    #[test]
    fn terminal_programs_use_the_process_name_not_the_thread_name() {
        let path = "/user.slice/app.slice/app-org.kde.konsole-1.scope";
        let groups = [(5, Group { path: path.into(), ..Group::default() })].into();
        let (mut key, value) = row(5, 2, 0);
        key.comm[..11].copy_from_slice(b"HTTP Client");
        key.tgid = 42;
        let names = [(42, "claude".to_string())].into();
        assert_eq!(samples(&[(key, value)], &groups, &HashMap::new(), &names)[0].app, "claude");
        // A program that has already exited keeps the thread name.
        assert_eq!(samples(&[(key, value)], &groups, &HashMap::new(), &HashMap::new())[0].app, "HTTP Client");
    }

    #[test]
    fn vanished_group_is_other() {
        assert_eq!(run(&[row(99, 2, 0)]), [("other".into(), Iface::Physical, false)]);
    }
}
