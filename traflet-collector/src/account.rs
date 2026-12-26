//! Turns ever-growing kernel counters into per-app increases.

use traflet_common::{Key, Value};
use std::collections::{BTreeMap, HashMap};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Iface {
    Loopback,
    Tunnel,
    Physical,
}

/// Where some traffic happened, and what made it.
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Origin {
    /// Connection name of the card it used.
    pub network: String,
    /// The process's executable and working folder, when it could be read.
    pub program: String,
    pub folder: String,
    /// The service, for apps that lump several together.
    pub unit: String,
    /// The other end was on a local network, not the internet.
    pub local: bool,
}

#[derive(Clone, Debug)]
pub struct Sample {
    pub key: Key,
    pub app: String,
    pub total: Value,
    pub origin: Origin,
    pub iface: Iface,
    pub vpn_carrier: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Delta {
    pub app: String,
    pub rx: u64,
    pub tx: u64,
    pub origin: Origin,
}

#[derive(Default)]
pub struct Accounts {
    last: HashMap<Key, Value>,
}

impl Accounts {
    /// Returns one delta per app and origin that grew since the last tick, sorted
    /// by both.
    pub fn tick(&mut self, samples: &[Sample]) -> Vec<Delta> {
        let mut grown = Vec::new();
        let mut seen = HashMap::with_capacity(samples.len());
        for s in samples {
            let before = self.last.get(&s.key).copied().unwrap_or_default();
            // A counter that went down was evicted and recreated by the kernel.
            let reset = s.total.rx < before.rx || s.total.tx < before.tx;
            let before = if reset { Value::default() } else { before };
            let (rx, tx) = (s.total.rx - before.rx, s.total.tx - before.tx);
            seen.insert(s.key, s.total);
            if s.iface != Iface::Loopback && (rx, tx) != (0, 0) {
                grown.push((s, rx, tx));
            }
        }
        // Keys that left the map are forgotten.
        self.last = seen;

        // Tunnelled bytes are already counted under the app that sent them.
        let tunnel_used = grown.iter().any(|(s, ..)| !s.vpn_carrier && s.iface == Iface::Tunnel);
        let mut by_app: BTreeMap<(&str, &Origin), (u64, u64)> = BTreeMap::new();
        for (s, rx, tx) in grown {
            if s.vpn_carrier && tunnel_used {
                continue;
            }
            let total = by_app.entry((&s.app, &s.origin)).or_default();
            total.0 += rx;
            total.1 += tx;
        }
        by_app
            .into_iter()
            .map(|((app, origin), (rx, tx))| Delta { app: app.into(), rx, tx, origin: origin.clone() })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn s(id: u64, app: &str, rx: u64, tx: u64, iface: Iface) -> Sample {
        Sample {
            key: Key { cgroup_id: id, ifindex: iface as u32, flags: 0, comm: [0; 16], tgid: 0, _pad: 0 },
            app: app.into(),
            total: Value { rx, tx },
            origin: Origin::default(),
            iface,
            vpn_carrier: app == "warp",
        }
    }

    fn d(app: &str, rx: u64, tx: u64) -> Delta {
        Delta { app: app.into(), rx, tx, origin: Origin::default() }
    }

    #[test]
    fn only_growth_counts() {
        let mut a = Accounts::default();
        assert_eq!(a.tick(&[s(1, "ff", 100, 10, Iface::Physical)]), vec![d("ff", 100, 10)]);
        assert_eq!(a.tick(&[s(1, "ff", 150, 10, Iface::Physical)]), vec![d("ff", 50, 0)]);
        assert_eq!(a.tick(&[s(1, "ff", 150, 10, Iface::Physical)]), vec![]);
    }

    #[test]
    fn counter_that_went_down_counts_from_zero() {
        let mut a = Accounts::default();
        a.tick(&[s(1, "ff", 100, 10, Iface::Physical)]);
        assert_eq!(a.tick(&[s(1, "ff", 30, 3, Iface::Physical)]), vec![d("ff", 30, 3)]);
    }

    #[test]
    fn same_app_in_two_cgroups_is_merged() {
        let mut a = Accounts::default();
        let got = a.tick(&[s(1, "ff", 1, 1, Iface::Physical), s(2, "ff", 2, 2, Iface::Physical)]);
        assert_eq!(got, vec![d("ff", 3, 3)]);
    }

    #[test]
    fn loopback_is_dropped() {
        let mut a = Accounts::default();
        assert_eq!(a.tick(&[s(1, "ff", 100, 100, Iface::Loopback)]), vec![]);
    }

    #[test]
    fn vpn_service_is_dropped_only_while_apps_use_the_tunnel() {
        let mut a = Accounts::default();
        let got = a.tick(&[s(1, "ff", 100, 10, Iface::Tunnel), s(2, "warp", 120, 12, Iface::Physical)]);
        assert_eq!(got, vec![d("ff", 100, 10)]);
        // Tunnel idle: only the service's new bytes count, not the dropped ones.
        let got = a.tick(&[s(1, "ff", 100, 10, Iface::Tunnel), s(2, "warp", 125, 12, Iface::Physical)]);
        assert_eq!(got, vec![d("warp", 5, 0)]);
    }

    #[test]
    fn the_same_app_on_two_networks_stays_apart() {
        let home = Origin { network: "Home".into(), ..Origin::default() };
        let office = Origin { network: "Office".into(), ..Origin::default() };
        let mut one = s(1, "firefox", 10, 1, Iface::Physical);
        one.origin = home.clone();
        let mut two = s(2, "firefox", 20, 2, Iface::Physical);
        two.origin = office.clone();
        let mut three = s(3, "firefox", 5, 0, Iface::Physical);
        three.origin = home.clone();
        let got = Accounts::default().tick(&[one, two, three]);
        assert_eq!(got.iter().map(|d| (d.origin.clone(), d.rx)).collect::<Vec<_>>(), [(home, 15), (office, 20)]);
    }
}
