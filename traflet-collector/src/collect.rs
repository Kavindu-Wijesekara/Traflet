//! Turns raw kernel rows into samples, using what is known about the host.

use crate::account::{Iface, Origin, Sample};
use crate::networks::Networks;
use crate::appkey::{app_key, is_container_helper};
use traflet_common::{Key, PRIVATE_PEER, Value};
use std::collections::{HashMap, HashSet};

#[derive(Clone, Debug, Default)]
pub struct Group {
    pub path: String,
    /// File name of the program running in it, when the label alone is not enough.
    pub program: String,
    /// The group's processes are in their own network namespace.
    pub own_netns: bool,
    /// Executable and working folder of its first process.
    pub main_program: String,
    pub main_folder: String,
}

/// What was read about a process while it ran.
#[derive(Clone, Debug, Default)]
pub struct Process {
    pub name: String,
    pub program: String,
    pub folder: String,
}

/// Apps that are really several services or programs under one name.
const LUMPED: &[&str] = &["system", "updates", "other"];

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

/// Forgets groups that are gone and that no counter refers to, so that making
/// and removing groups cannot use up memory.
pub fn prune(groups: &mut HashMap<u64, Group>, existing: &HashSet<u64>, rows: &[(Key, Value)]) {
    let counted: HashSet<u64> = rows.iter().map(|(key, _)| key.cgroup_id).collect();
    groups.retain(|id, _| existing.contains(id) || counted.contains(id));
}

pub fn samples(
    rows: &[(Key, Value)],
    groups: &HashMap<u64, Group>,
    interfaces: &HashMap<u32, Iface>,
    processes: &HashMap<u32, Process>,
    networks: &Networks,
) -> Vec<Sample> {
    let unknown = Group::default();
    rows.iter()
        .map(|&(key, total)| {
            let group = groups.get(&key.cgroup_id).unwrap_or(&unknown);
            let thread = String::from_utf8_lossy(&key.comm);
            let process = processes.get(&key.tgid);
            let program = process.map_or_else(|| thread.trim_end_matches('\0'), |p| p.name.as_str());
            let app = app_key(&group.path, program, &group.program);
            // Only containers: browser sandboxes have namespaces of their own
            // too. A helper's sockets are the host's.
            let inside = group.own_netns && app == "containers" && !is_container_helper(program);
            let iface = if !inside {
                interfaces.get(&key.ifindex).copied().unwrap_or(Iface::Physical)
            } else if key.ifindex == 1 || key.flags & PRIVATE_PEER != 0 || group.path.starts_with("/user.slice/") {
                // Interface 1 is always a namespace's own loopback. A user's
                // own container is counted again by its helper on the host.
                Iface::Loopback
            } else {
                Iface::Physical
            };
            // A container's card numbers are its own, and a tunnel rides on the
            // default network.
            let card = (iface == Iface::Physical && !inside).then_some(key.ifindex);
            let unit = if LUMPED.contains(&app.as_str()) { group.path.rsplit('/').next().unwrap_or("") } else { "" };
            // A socket opened before the service started has no known creator.
            // The group's main process is the best answer for those only.
            let (program, folder) = match process {
                Some(p) => (p.program.clone(), p.folder.clone()),
                None if key.tgid == 0 => (group.main_program.clone(), group.main_folder.clone()),
                None => Default::default(),
            };
            let origin = Origin {
                network: networks.name(card),
                program,
                folder,
                unit: unit.into(),
                local: key.flags & PRIVATE_PEER != 0,
            };
            Sample {
                key,
                origin,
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
        samples(rows, &groups(), &interfaces, &HashMap::new(), &Networks::default())
            .into_iter()
            .map(|s| (s.app, s.iface, s.vpn_carrier))
            .collect()
    }

    #[test]
    fn a_gone_group_is_kept_only_while_it_has_counters() {
        let mut all = groups();
        prune(&mut all, &[1].into(), &[row(2, 2, 0)]);
        let mut left: Vec<_> = all.into_keys().collect();
        left.sort();
        assert_eq!(left, [1, 2]);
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
    fn a_users_own_container_is_left_to_its_helper() {
        let path = "/user.slice/user-1000.slice/libpod-ab.scope/container";
        let groups = [(1, Group { path: path.into(), own_netns: true, ..Group::default() })].into();
        let got = samples(&[row(1, 2, 0)], &groups, &HashMap::new(), &HashMap::new(), &Networks::default());
        assert_eq!(got[0].iface, Iface::Loopback);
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
        let got = samples(&[row(5, 7, PRIVATE_PEER)], &groups, &interfaces, &HashMap::new(), &Networks::default());
        assert_eq!(got[0].iface, Iface::Tunnel);
    }

    #[test]
    fn terminal_programs_use_the_process_name_not_the_thread_name() {
        let path = "/user.slice/app.slice/app-org.kde.konsole-1.scope";
        let groups = [(5, Group { path: path.into(), ..Group::default() })].into();
        let (mut key, value) = row(5, 2, 0);
        key.comm[..11].copy_from_slice(b"HTTP Client");
        key.tgid = 42;
        let names = [(42, Process { name: "claude".into(), ..Process::default() })].into();
        assert_eq!(samples(&[(key, value)], &groups, &HashMap::new(), &names, &Networks::default())[0].app, "claude");
        // A program that has already exited keeps the thread name.
        assert_eq!(samples(&[(key, value)], &groups, &HashMap::new(), &HashMap::new(), &Networks::default())[0].app, "HTTP Client");
    }

    #[test]
    fn vanished_group_is_other() {
        assert_eq!(run(&[row(99, 2, 0)]), [("other".into(), Iface::Physical, false)]);
    }

    fn networks() -> Networks {
        Networks { cards: [(2, "Home WiFi".to_string()), (3, "Office".to_string())].into(), default: "Office".into() }
    }

    #[test]
    fn traffic_is_tagged_with_its_cards_network_and_tunnels_with_the_default() {
        let interfaces = [(2, Iface::Physical), (7, Iface::Tunnel)].into();
        let got = samples(&[row(1, 2, 0), row(1, 7, 0)], &HashMap::new(), &interfaces, &HashMap::new(), &networks());
        assert_eq!(got[0].origin.network, "Home WiFi");
        assert_eq!(got[1].origin.network, "Office");
    }

    #[test]
    fn a_process_supplies_program_and_folder_and_lumps_keep_their_unit() {
        let groups = [
            (1, Group { path: "/system.slice/cups.service".into(), ..Group::default() }),
            (2, Group { path: "/user.slice/app-org.kde.konsole-7.scope".into(), ..Group::default() }),
        ]
        .into();
        let node = Process { name: "node".into(), program: "/usr/bin/node".into(), folder: "/srv/shop".into() };
        let processes = [(9, node)].into();
        let mut in_terminal = row(2, 2, 0);
        in_terminal.0.tgid = 9;
        let got = samples(&[row(1, 2, 0), in_terminal], &groups, &HashMap::new(), &processes, &Networks::default());
        assert_eq!((got[0].app.as_str(), got[0].origin.unit.as_str()), ("system", "cups.service"));
        assert_eq!(got[1].app, "node");
        assert_eq!(got[1].origin.program, "/usr/bin/node");
        assert_eq!(got[1].origin.folder, "/srv/shop");
        assert_eq!(got[1].origin.unit, "");
    }

    #[test]
    fn a_private_peer_makes_traffic_local() {
        let got = samples(&[row(1, 2, 0), row(1, 2, PRIVATE_PEER)], &HashMap::new(), &HashMap::new(), &HashMap::new(), &Networks::default());
        assert_eq!((got[0].origin.local, got[1].origin.local), (false, true));
    }

    #[test]
    fn a_socket_older_than_the_service_takes_the_groups_main_process() {
        let group = Group {
            path: "/system.slice/avahi-daemon.service".into(),
            main_program: "/usr/sbin/avahi-daemon".into(),
            main_folder: "/".into(),
            ..Group::default()
        };
        let groups = [(1, group)].into();
        let mut exited = row(1, 2, 0);
        exited.0.tgid = 77;
        let got = samples(&[row(1, 2, 0), exited], &groups, &HashMap::new(), &HashMap::new(), &Networks::default());
        assert_eq!((got[0].origin.program.as_str(), got[0].origin.folder.as_str()), ("/usr/sbin/avahi-daemon", "/"));
        // A known creator that has exited is not guessed at.
        assert_eq!(got[1].origin.program, "");
    }
}
