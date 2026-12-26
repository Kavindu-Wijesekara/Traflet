//! Read-only view of the collector's database.

use rusqlite::{Connection, OpenFlags, OptionalExtension, Result, params};
use std::path::Path;
use std::time::Duration;

/// The collector writes a heartbeat every 30 s.
const STALE_AFTER_SECS: u64 = 120;

/// Bytes under one app key, on one day or in one hour of a day.
pub struct Usage<When> {
    pub when: When,
    pub app: String,
    pub rx: u64,
    pub tx: u64,
}

/// `None` when there is no database yet. It is never created here.
pub fn open(path: &Path) -> Result<Option<Connection>> {
    if matches!(path.try_exists(), Ok(false)) {
        return Ok(None);
    }
    let conn = Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_ONLY)?;
    conn.busy_timeout(Duration::from_millis(500))?;
    Ok(Some(conn))
}

pub fn days(conn: &Connection, from: &str, to: &str) -> Result<Vec<Usage<String>>> {
    conn.prepare("SELECT day, app, rx_bytes, tx_bytes FROM usage WHERE day BETWEEN ?1 AND ?2")?
        .query_map(params![from, to], |r| {
            Ok(Usage { when: r.get(0)?, app: r.get(1)?, rx: bytes(r.get(2)?), tx: bytes(r.get(3)?) })
        })?
        .collect()
}

pub fn first_day(conn: &Connection) -> Result<Option<String>> {
    conn.query_row("SELECT MIN(day) FROM usage", [], |r| r.get(0))
}

/// Empty for days from before hourly totals, and for a database that has none.
pub fn hours(conn: &Connection, day: &str) -> Result<Vec<Usage<u8>>> {
    let exists = conn
        .query_row("SELECT 1 FROM sqlite_master WHERE type = 'table' AND name = 'usage_hourly'", [], |_| Ok(()))
        .optional()?
        .is_some();
    if !exists {
        return Ok(Vec::new());
    }
    conn.prepare("SELECT hour, app, rx_bytes, tx_bytes FROM usage_hourly WHERE day = ?1")?
        .query_map([day], |r| {
            Ok(Usage { when: r.get(0)?, app: r.get(1)?, rx: bytes(r.get(2)?), tx: bytes(r.get(3)?) })
        })?
        .collect()
}

/// Whether the collector has stopped writing.
pub fn stale(conn: &Connection, now_secs: u64) -> Result<bool> {
    let beat: Option<i64> = conn.query_row("SELECT ts FROM heartbeat", [], |r| r.get(0)).optional()?;
    Ok(beat.is_none_or(|ts| now_secs.saturating_sub(bytes(ts)) > STALE_AFTER_SECS))
}

fn bytes(stored: i64) -> u64 {
    stored.max(0) as u64
}
