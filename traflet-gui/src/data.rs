//! Read-only view of the collector's database.

use rusqlite::{Connection, OpenFlags, OptionalExtension};
use std::path::Path;
use std::time::Duration;

/// The collector writes a heartbeat every 30 s.
const STALE_AFTER_SECS: u64 = 120;

#[derive(Debug, PartialEq, Eq)]
pub struct Day {
    pub day: String,
    pub total: u64,
}

#[derive(Debug, PartialEq, Eq)]
pub struct AppUsage {
    pub app: String,
    pub rx: u64,
    pub tx: u64,
}

#[derive(Debug, PartialEq, Eq)]
pub enum State {
    NeverRan,
    Failed(String),
    Ready { days: Vec<Day>, apps: Vec<AppUsage>, selected: Option<String>, stale: bool },
}

/// `wanted` is the day picked in the window; the newest day is used if it is
/// unset or gone.
pub fn load(path: &Path, wanted: Option<&str>, now: u64) -> State {
    if matches!(path.try_exists(), Ok(false)) {
        return State::NeverRan;
    }
    read(path, wanted, now).unwrap_or_else(|e| State::Failed(e.to_string()))
}

fn read(path: &Path, wanted: Option<&str>, now: u64) -> rusqlite::Result<State> {
    let conn = Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_ONLY)?;
    conn.busy_timeout(Duration::from_millis(500))?;

    let days: Vec<Day> = conn
        .prepare("SELECT day, SUM(rx_bytes + tx_bytes) FROM usage GROUP BY day ORDER BY day DESC")?
        .query_map([], |r| Ok(Day { day: r.get(0)?, total: r.get::<_, i64>(1)? as u64 }))?
        .collect::<rusqlite::Result<_>>()?;

    let selected = wanted
        .filter(|w| days.iter().any(|d| d.day == *w))
        .map(str::to_string)
        .or_else(|| days.first().map(|d| d.day.clone()));

    let apps = conn
        .prepare(
            "SELECT app, rx_bytes, tx_bytes FROM usage WHERE day = ?1
             ORDER BY rx_bytes + tx_bytes DESC, app",
        )?
        .query_map([selected.as_deref()], |r| {
            Ok(AppUsage {
                app: r.get(0)?,
                rx: r.get::<_, i64>(1)? as u64,
                tx: r.get::<_, i64>(2)? as u64,
            })
        })?
        .collect::<rusqlite::Result<_>>()?;

    let beat: Option<i64> = conn
        .query_row("SELECT ts FROM heartbeat", [], |r| r.get(0))
        .optional()?;
    let stale = beat.is_none_or(|ts| now.saturating_sub(ts as u64) > STALE_AFTER_SECS);

    Ok(State::Ready { days, apps, selected, stale })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn db(dir: &tempfile::TempDir) -> std::path::PathBuf {
        let path = dir.path().join("u.db");
        Connection::open(&path)
            .unwrap()
            .execute_batch(
                "CREATE TABLE usage (day TEXT, app TEXT, rx_bytes INTEGER, tx_bytes INTEGER, PRIMARY KEY (day, app));
                 CREATE TABLE heartbeat (id INTEGER PRIMARY KEY, ts INTEGER);
                 INSERT INTO usage VALUES ('2026-12-25','firefox',10,1), ('2026-12-26','small',5,0), ('2026-12-26','big',50,7);
                 INSERT INTO heartbeat VALUES (1, 1000);",
            )
            .unwrap();
        path
    }

    fn ready(state: State) -> (Vec<Day>, Vec<AppUsage>, Option<String>, bool) {
        match state {
            State::Ready { days, apps, selected, stale } => (days, apps, selected, stale),
            other => panic!("not ready: {other:?}"),
        }
    }

    #[test]
    fn days_are_newest_first_and_apps_largest_first() {
        let dir = tempfile::tempdir().unwrap();
        let (days, apps, selected, stale) = ready(load(&db(&dir), None, 1010));
        assert_eq!(days, vec![
            Day { day: "2026-12-26".into(), total: 62 },
            Day { day: "2026-12-25".into(), total: 11 },
        ]);
        assert_eq!(apps.iter().map(|a| a.app.as_str()).collect::<Vec<_>>(), ["big", "small"]);
        assert_eq!(selected.as_deref(), Some("2026-12-26"));
        assert!(!stale);
    }

    #[test]
    fn picked_day_is_kept_and_old_heartbeat_is_stale() {
        let dir = tempfile::tempdir().unwrap();
        let (_, apps, selected, stale) = ready(load(&db(&dir), Some("2026-12-25"), 1121));
        assert_eq!(apps, vec![AppUsage { app: "firefox".into(), rx: 10, tx: 1 }]);
        assert_eq!(selected.as_deref(), Some("2026-12-25"));
        assert!(stale);
    }

    #[test]
    fn missing_database_is_never_ran_and_is_not_created() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("none.db");
        assert_eq!(load(&path, None, 0), State::NeverRan);
        assert!(!path.exists());
    }

    #[test]
    fn damaged_database_reports_failure() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("bad.db");
        std::fs::write(&path, b"this is not a database, not even close").unwrap();
        assert!(matches!(load(&path, None, 0), State::Failed(_)));
    }
}
