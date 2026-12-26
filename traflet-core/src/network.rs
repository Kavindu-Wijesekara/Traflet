//! Splitting usage by network and by whether it used the internet. Totals from
//! before these were recorded are what the detailed rows do not account for, so
//! they count as internet traffic on no recorded network.

use crate::db::{self, Detail, Usage};
use rusqlite::{Connection, Result};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap};
use std::hash::Hash;

/// The label of usage that has no network recorded.
pub const NOT_RECORDED: &str = "Not recorded";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Traffic {
    #[default]
    All,
    Internet,
    Local,
}

/// Which part of the usage is wanted.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct Filter {
    /// A network label. `None` is every network.
    pub network: Option<String>,
    pub traffic: Traffic,
}

/// What a network is shown as.
pub fn label(labels: &BTreeMap<String, String>, network: &str) -> String {
    match labels.get(network) {
        Some(label) => label.clone(),
        None if network.is_empty() => "Unknown network".into(),
        None => network.into(),
    }
}

/// Detailed rows of one kind of traffic, on the wanted network.
pub fn details(
    conn: &Connection,
    from: &str,
    to: &str,
    filter: &Filter,
    labels: &BTreeMap<String, String>,
) -> Result<Vec<Detail>> {
    let mut rows = match filter.traffic {
        Traffic::All => db::details(conn, "usage_detail", from, to)?,
        Traffic::Local => db::details(conn, "usage_local", from, to)?,
        Traffic::Internet => {
            let local = db::details(conn, "usage_local", from, to)?;
            let mut less = sums(local.iter().map(|d| (place_of(d), d.rx, d.tx)));
            let mut rows = db::details(conn, "usage_detail", from, to)?;
            rows.retain_mut(|d| take(&mut less, &place_of(d), &mut d.rx, &mut d.tx));
            rows
        }
    };
    if let Some(wanted) = &filter.network {
        rows.retain(|d| label(labels, &d.network) == *wanted);
    }
    Ok(rows)
}

/// Daily rows by app key.
pub fn days(
    conn: &Connection,
    from: &str,
    to: &str,
    filter: &Filter,
    labels: &BTreeMap<String, String>,
) -> Result<Vec<Usage<String>>> {
    rows(conn, from, to, filter, labels, || db::days(conn, from, to), |d| d.day.clone())
}

/// Hourly rows by app key.
pub fn hourly(
    conn: &Connection,
    from: &str,
    to: &str,
    filter: &Filter,
    labels: &BTreeMap<String, String>,
) -> Result<Vec<Usage<(String, u8)>>> {
    rows(conn, from, to, filter, labels, || db::hourly(conn, from, to), |d| (d.day.clone(), d.hour))
}

/// `totals` reads the table holding everything, `when` is how its rows are keyed.
fn rows<When: Clone + Eq + Hash>(
    conn: &Connection,
    from: &str,
    to: &str,
    filter: &Filter,
    labels: &BTreeMap<String, String>,
    totals: impl Fn() -> Result<Vec<Usage<When>>>,
    when: impl Fn(&Detail) -> When,
) -> Result<Vec<Usage<When>>> {
    let less = |table: &str| -> Result<Vec<Usage<When>>> {
        let part = db::details(conn, table, from, to)?;
        let mut less = sums(part.iter().map(|d| ((when(d), d.app.clone()), d.rx, d.tx)));
        let mut rows = totals()?;
        rows.retain_mut(|r| take(&mut less, &(r.when.clone(), r.app.clone()), &mut r.rx, &mut r.tx));
        Ok(rows)
    };
    let detailed = || -> Result<Vec<Usage<When>>> {
        Ok(details(conn, from, to, filter, labels)?
            .into_iter()
            .map(|d| Usage { when: when(&d), app: d.app, rx: d.rx, tx: d.tx })
            .collect())
    };
    match (filter.network.as_deref(), filter.traffic) {
        (Some(NOT_RECORDED), Traffic::Local) => Ok(Vec::new()),
        (Some(NOT_RECORDED), _) => less("usage_detail"),
        (Some(_), _) | (None, Traffic::Local) => detailed(),
        (None, Traffic::All) => totals(),
        (None, Traffic::Internet) => less("usage_local"),
    }
}

type PlaceKey = (String, u8, String, String, String, String, String);

fn place_of(d: &Detail) -> PlaceKey {
    let text = |s: &String| s.clone();
    (text(&d.day), d.hour, text(&d.app), text(&d.network), text(&d.program), text(&d.folder), text(&d.unit))
}

fn sums<K: Eq + Hash>(rows: impl Iterator<Item = (K, u64, u64)>) -> HashMap<K, (u64, u64)> {
    let mut sums: HashMap<K, (u64, u64)> = HashMap::new();
    for (key, rx, tx) in rows {
        let sum = sums.entry(key).or_default();
        sum.0 += rx;
        sum.1 += tx;
    }
    sums
}

/// Takes what `less` holds for `key` off a row, using it up, so that several
/// rows under one key lose it only once. False when nothing is left.
fn take<K: Eq + Hash>(less: &mut HashMap<K, (u64, u64)>, key: &K, rx: &mut u64, tx: &mut u64) -> bool {
    if let Some(left) = less.get_mut(key) {
        let (r, t) = ((*rx).min(left.0), (*tx).min(left.1));
        (*rx, *tx, left.0, left.1) = (*rx - r, *tx - t, left.0 - r, left.1 - t);
    }
    *rx + *tx > 0
}
