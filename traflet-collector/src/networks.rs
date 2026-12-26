//! Which network each card is on, so that traffic can be told apart by place.

use std::collections::HashMap;

#[derive(Clone, Debug, Default)]
pub struct Networks {
    /// Network name by card number.
    pub cards: HashMap<u32, String>,
    /// The network the default route uses.
    pub default: String,
}

impl Networks {
    /// The network of a card, or the default one.
    pub fn name(&self, card: Option<u32>) -> String {
        card.and_then(|c| self.cards.get(&c)).unwrap_or(&self.default).clone()
    }
}

/// Connection names by device, from `nmcli -t -f NAME,DEVICE connection show
/// --active`, which puts a backslash before a ":" inside a name.
pub fn connections(text: &str) -> HashMap<String, String> {
    text.lines()
        .filter_map(|line| {
            let (name, device) = line.rsplit_once(':')?;
            let mut escaped = false;
            let name: String = name
                .chars()
                .filter(|&c| {
                    let drop = c == '\\' && !escaped;
                    escaped = drop;
                    !drop
                })
                .collect();
            (!device.is_empty()).then(|| (device.to_string(), name))
        })
        .collect()
}

/// The device of the lowest-metric default route in `/proc/net/route` that
/// `real` accepts.
pub fn default_device(routes: &str, real: impl Fn(&str) -> bool) -> Option<&str> {
    routes
        .lines()
        .skip(1)
        .filter_map(|line| {
            let fields: Vec<_> = line.split_whitespace().collect();
            let (device, metric) = (*fields.first()?, fields.get(6)?.parse::<u32>().ok()?);
            (fields.get(1) == Some(&"00000000") && real(device)).then_some((metric, device))
        })
        .min()
        .map(|(_, device)| device)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nmcli_names_are_read_by_device_with_escapes_undone() {
        let got = connections("Home\\: 5G:wlp3s0\nWired connection 1:enp2s0\nidle:\n");
        assert_eq!(got["wlp3s0"], "Home: 5G");
        assert_eq!(got["enp2s0"], "Wired connection 1");
        assert_eq!(got.len(), 2);
    }

    #[test]
    fn the_default_is_the_best_route_on_a_real_card() {
        let routes = "Iface\tDestination\tGateway\tFlags\tRefCnt\tUse\tMetric\tMask\n\
            tun0\t00000000\t0\t0003\t0\t0\t50\t00000000\n\
            wlp3s0\t00000000\t0\t0003\t0\t0\t600\t00000000\n\
            enp2s0\t00000000\t0\t0003\t0\t0\t100\t00000000\n\
            enp2s0\t0001A8C0\t0\t0001\t0\t0\t1\t00FFFFFF\n";
        assert_eq!(default_device(routes, |d| d != "tun0"), Some("enp2s0"));
        assert_eq!(default_device("Iface\n", |_| true), None);
    }
}
