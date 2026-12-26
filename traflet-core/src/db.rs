//! Read-only view of the collector's database.

use rusqlite::{Connection, Error, OpenFlags, OptionalExtension, Result, ffi, params};
use std::io::ErrorKind;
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

/// Bytes of one app in one hour, on one network, from one program and place.
pub struct Detail {
    pub day: String,
    pub hour: u8,
    pub app: String,
    pub network: String,
    pub program: String,
    pub folder: String,
    pub unit: String,
    pub rx: u64,
    pub tx: u64,
}

/// `None` when there is no database yet. It is never created here.
pub fn open(path: &Path) -> Result<Option<Connection>> {
    match path.try_exists() {
        Ok(false) => return Ok(None),
        Err(error) if error.kind() == ErrorKind::PermissionDenied => return Err(no_access()),
        _ => {}
    }
    let conn = Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_ONLY)?;
    conn.busy_timeout(Duration::from_millis(500))?;
    Ok(Some(conn))
}

fn no_access() -> Error {
    Error::SqliteFailure(
        ffi::Error::new(ffi::SQLITE_PERM),
        Some("Your account may not read the history yet. Run: sudo usermod -aG traflet $USER, then log out and in again.".into()),
    )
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

pub fn first_detail_day(conn: &Connection) -> Result<Option<String>> {
    if !has_table(conn, "usage_detail")? {
        return Ok(None);
    }
    conn.query_row("SELECT MIN(day) FROM usage_detail", [], |r| r.get(0))
}

/// Every hour in the range, with its day.
pub fn hourly(conn: &Connection, from: &str, to: &str) -> Result<Vec<Usage<(String, u8)>>> {
    if !has_table(conn, "usage_hourly")? {
        return Ok(Vec::new());
    }
    conn.prepare("SELECT day, hour, app, rx_bytes, tx_bytes FROM usage_hourly WHERE day BETWEEN ?1 AND ?2")?
        .query_map(params![from, to], |r| {
            Ok(Usage { when: (r.get(0)?, r.get(1)?), app: r.get(2)?, rx: bytes(r.get(3)?), tx: bytes(r.get(4)?) })
        })?
        .collect()
}

/// Rows of `usage_detail` or `usage_local`. Empty for a database from before
/// the table existed.
pub fn details(conn: &Connection, table: &str, from: &str, to: &str) -> Result<Vec<Detail>> {
    if !has_table(conn, table)? {
        return Ok(Vec::new());
    }
    conn.prepare(&format!(
        "SELECT day, hour, app, network, program, folder, unit, rx_bytes, tx_bytes
         FROM {table} WHERE day BETWEEN ?1 AND ?2"
    ))?
    .query_map(params![from, to], |r| {
        Ok(Detail {
            day: r.get(0)?,
            hour: r.get(1)?,
            app: r.get(2)?,
            network: r.get(3)?,
            program: r.get(4)?,
            folder: r.get(5)?,
            unit: r.get(6)?,
            rx: bytes(r.get(7)?),
            tx: bytes(r.get(8)?),
        })
    })?
    .collect()
}

pub fn networks(conn: &Connection) -> Result<Vec<String>> {
    if !has_table(conn, "usage_detail")? {
        return Ok(Vec::new());
    }
    conn.prepare("SELECT DISTINCT network FROM usage_detail WHERE network <> '' ORDER BY network")?
        .query_map([], |r| r.get(0))?
        .collect()
}

/// Each app key with the days it has totals for.
pub fn app_days(conn: &Connection) -> Result<Vec<(String, String, String)>> {
    conn.prepare("SELECT app, MIN(day), MAX(day) FROM usage GROUP BY app")?
        .query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))?
        .collect()
}

fn has_table(conn: &Connection, name: &str) -> Result<bool> {
    Ok(conn
        .query_row("SELECT 1 FROM sqlite_master WHERE type = 'table' AND name = ?1", [name], |_| Ok(()))
        .optional()?
        .is_some())
}

/// Whether the collector has stopped writing.
pub fn stale(conn: &Connection, now_secs: u64) -> Result<bool> {
    let beat: Option<i64> = conn.query_row("SELECT ts FROM heartbeat", [], |r| r.get(0)).optional()?;
    Ok(beat.is_none_or(|ts| now_secs.saturating_sub(bytes(ts)) > STALE_AFTER_SECS))
}

fn bytes(stored: i64) -> u64 {
    stored.max(0) as u64
}
