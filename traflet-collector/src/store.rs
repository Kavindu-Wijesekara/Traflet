//! Daily totals in SQLite. The collector is the only writer.

use rusqlite::{Connection, Result, params};
use std::path::Path;
use std::time::Duration;

pub struct Store {
    conn: Connection,
}

impl Store {
    pub fn open(path: &Path) -> Result<Store> {
        let conn = Connection::open(path)?;
        conn.busy_timeout(Duration::from_secs(5))?;
        // Default rollback journal on purpose: a WAL database cannot be read
        // by a user without write access to it.
        conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS usage (
                 day TEXT NOT NULL,
                 app TEXT NOT NULL,
                 rx_bytes INTEGER NOT NULL,
                 tx_bytes INTEGER NOT NULL,
                 PRIMARY KEY (day, app)
             );
             CREATE TABLE IF NOT EXISTS heartbeat (
                 id INTEGER PRIMARY KEY CHECK (id = 1),
                 ts INTEGER NOT NULL
             );",
        )?;
        Ok(Store { conn })
    }

    pub fn add(&self, day: &str, app: &str, rx: u64, tx: u64) -> Result<()> {
        self.conn.execute(
            "INSERT INTO usage (day, app, rx_bytes, tx_bytes) VALUES (?1, ?2, ?3, ?4)
             ON CONFLICT (day, app) DO UPDATE SET
                 rx_bytes = rx_bytes + excluded.rx_bytes,
                 tx_bytes = tx_bytes + excluded.tx_bytes",
            params![day, app, rx as i64, tx as i64],
        )?;
        Ok(())
    }

    /// Records that the collector is alive (Unix seconds).
    pub fn heartbeat(&self, now: u64) -> Result<()> {
        self.conn.execute(
            "INSERT OR REPLACE INTO heartbeat (id, ts) VALUES (1, ?1)",
            params![now as i64],
        )?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rusqlite::OpenFlags;

    fn rows(conn: &Connection) -> Vec<(String, String, i64, i64)> {
        let mut stmt = conn.prepare("SELECT day, app, rx_bytes, tx_bytes FROM usage ORDER BY day, app").unwrap();
        stmt.query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)))
            .unwrap()
            .map(|r| r.unwrap())
            .collect()
    }

    #[test]
    fn adding_twice_sums_and_days_stay_separate() {
        let dir = tempfile::tempdir().unwrap();
        let store = Store::open(&dir.path().join("u.db")).unwrap();
        store.add("2026-12-25", "firefox", 10, 1).unwrap();
        store.add("2026-12-25", "firefox", 5, 2).unwrap();
        store.add("2026-12-26", "firefox", 7, 3).unwrap();
        assert_eq!(
            rows(&store.conn),
            vec![
                ("2026-12-25".into(), "firefox".into(), 15, 3),
                ("2026-12-26".into(), "firefox".into(), 7, 3),
            ]
        );
    }

    #[test]
    fn reader_can_read_while_writer_is_open() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("u.db");
        let store = Store::open(&path).unwrap();
        store.add("2026-12-26", "firefox", 1, 1).unwrap();
        store.heartbeat(100).unwrap();
        store.heartbeat(200).unwrap();
        let reader = Connection::open_with_flags(&path, OpenFlags::SQLITE_OPEN_READ_ONLY).unwrap();
        assert_eq!(rows(&reader).len(), 1);
        let beats: (i64, i64) = reader
            .query_row("SELECT count(*), max(ts) FROM heartbeat", [], |r| Ok((r.get(0)?, r.get(1)?)))
            .unwrap();
        assert_eq!(beats, (1, 200));
    }
}
