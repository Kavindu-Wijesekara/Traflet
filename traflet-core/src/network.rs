//! Splitting usage by network. Totals from before networks were recorded are
//! what the detailed rows do not account for.

use crate::db::{self, Detail, Usage};
use rusqlite::{Connection, Result};
use std::collections::{BTreeMap, HashMap};

/// The label of usage that has no network recorded.
pub const NOT_RECORDED: &str = "Not recorded";

/// What a network is shown as.
pub fn label(labels: &BTreeMap<String, String>, network: &str) -> String {
    match labels.get(network) {
        Some(label) => label.clone(),
        None if network.is_empty() => "Unknown network".into(),
        None => network.into(),
    }
}

/// Hourly or daily rows of one label. `None` wants everything.
pub fn days(
    conn: &Connection,
    from: &str,
    to: &str,
    wanted: Option<&str>,
    labels: &BTreeMap<String, String>,
) -> Result<Vec<Usage<String>>> {
    let totals = || db::days(conn, from, to);
    match wanted {
        None => totals(),
        Some(NOT_RECORDED) => Ok(left_over(totals()?, db::details(conn, from, to)?, |d| d.day.clone())),
        Some(wanted) => Ok(db::details(conn, from, to)?
            .into_iter()
            .filter(|d| label(labels, &d.network) == wanted)
            .map(|d| Usage { when: d.day, app: d.app, rx: d.rx, tx: d.tx })
            .collect()),
    }
}

pub fn hourly(
    conn: &Connection,
    from: &str,
    to: &str,
    wanted: Option<&str>,
    labels: &BTreeMap<String, String>,
) -> Result<Vec<Usage<(String, u8)>>> {
    let totals = || db::hourly(conn, from, to);
    match wanted {
        None => totals(),
        Some(NOT_RECORDED) => Ok(left_over(totals()?, db::details(conn, from, to)?, |d| (d.day.clone(), d.hour))),
        Some(wanted) => Ok(db::details(conn, from, to)?
            .into_iter()
            .filter(|d| label(labels, &d.network) == wanted)
            .map(|d| Usage { when: (d.day, d.hour), app: d.app, rx: d.rx, tx: d.tx })
            .collect()),
    }
}

/// `totals` less what `details` covers, dropping rows with nothing left.
fn left_over<When: Clone + Eq + std::hash::Hash>(
    totals: Vec<Usage<When>>,
    details: Vec<Detail>,
    when: impl Fn(&Detail) -> When,
) -> Vec<Usage<When>> {
    let mut covered: HashMap<(When, String), (u64, u64)> = HashMap::new();
    for detail in details {
        let sum = covered.entry((when(&detail), detail.app.clone())).or_default();
        sum.0 += detail.rx;
        sum.1 += detail.tx;
    }
    totals
        .into_iter()
        .filter_map(|mut row| {
            let (rx, tx) = covered.get(&(row.when.clone(), row.app.clone())).copied().unwrap_or_default();
            (row.rx, row.tx) = (row.rx.saturating_sub(rx), row.tx.saturating_sub(tx));
            (row.rx + row.tx > 0).then_some(row)
        })
        .collect()
}
