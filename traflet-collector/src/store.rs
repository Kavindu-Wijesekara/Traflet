//! Daily and hourly totals in SQLite. The collector is the only writer.

use crate::account::Origin;
use rusqlite::{Connection, Result, params};
use std::fs::OpenOptions;
use std::os::unix::fs::OpenOptionsExt;
use std::path::Path;
use std::time::Duration;

pub struct Store {
    conn: Connection,
}

impl Store {
    pub fn open(path: &Path) -> Result<Store> {
        // Made here so that it is never open to every account, also when the
        // collector is started by hand. SQLite gives its journal the same mode.
        // A failure shows up when SQLite opens it.
        let _ = OpenOptions::new().append(true).create(true).mode(0o640).open(path);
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
             CREATE TABLE IF NOT EXISTS usage_hourly (
                 day TEXT NOT NULL,
                 hour INTEGER NOT NULL,
                 app TEXT NOT NULL,
                 rx_bytes INTEGER NOT NULL,
                 tx_bytes INTEGER NOT NULL,
                 PRIMARY KEY (day, hour, app)
             );
             CREATE TABLE IF NOT EXISTS usage_detail (
                 day TEXT NOT NULL,
                 hour INTEGER NOT NULL,
                 app TEXT NOT NULL,
                 network TEXT NOT NULL,
                 program TEXT NOT NULL,
                 folder TEXT NOT NULL,
                 unit TEXT NOT NULL,
                 rx_bytes INTEGER NOT NULL,
                 tx_bytes INTEGER NOT NULL,
                 PRIMARY KEY (day, hour, app, network, program, folder, unit)
             );
             CREATE TABLE IF NOT EXISTS usage_local (
                 day TEXT NOT NULL,
                 hour INTEGER NOT NULL,
                 app TEXT NOT NULL,
                 network TEXT NOT NULL,
                 program TEXT NOT NULL,
                 folder TEXT NOT NULL,
                 unit TEXT NOT NULL,
                 rx_bytes INTEGER NOT NULL,
                 tx_bytes INTEGER NOT NULL,
                 PRIMARY KEY (day, hour, app, network, program, folder, unit)
             );
             CREATE TABLE IF NOT EXISTS heartbeat (
                 id INTEGER PRIMARY KEY CHECK (id = 1),
                 ts INTEGER NOT NULL
             );",
        )?;
        Ok(Store { conn })
    }

    /// Adds to the day's, the hour's and the detailed totals, all or none. `day` and
    /// `hour` are local time.
    pub fn add(&self, day: &str, hour: u8, app: &str, from: &Origin, rx: u64, tx: u64) -> Result<()> {
        let change = self.conn.unchecked_transaction()?;
        change.execute(
            "INSERT INTO usage (day, app, rx_bytes, tx_bytes) VALUES (?1, ?2, ?3, ?4)
             ON CONFLICT (day, app) DO UPDATE SET
                 rx_bytes = rx_bytes + excluded.rx_bytes,
                 tx_bytes = tx_bytes + excluded.tx_bytes",
            params![day, app, rx as i64, tx as i64],
        )?;
        change.execute(
            "INSERT INTO usage_hourly (day, hour, app, rx_bytes, tx_bytes) VALUES (?1, ?2, ?3, ?4, ?5)
             ON CONFLICT (day, hour, app) DO UPDATE SET
                 rx_bytes = rx_bytes + excluded.rx_bytes,
                 tx_bytes = tx_bytes + excluded.tx_bytes",
            params![day, hour, app, rx as i64, tx as i64],
        )?;
        // The local part has a table of its own with the same shape.
        let tables: &[&str] = if from.local { &["usage_detail", "usage_local"] } else { &["usage_detail"] };
        for table in tables {
            change.execute(
                &format!(
                    "INSERT INTO {table} (day, hour, app, network, program, folder, unit, rx_bytes, tx_bytes)
                     VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)
                     ON CONFLICT (day, hour, app, network, program, folder, unit) DO UPDATE SET
                         rx_bytes = rx_bytes + excluded.rx_bytes,
                         tx_bytes = tx_bytes + excluded.tx_bytes"
                ),
                params![day, hour, app, from.network, from.program, from.folder, from.unit, rx as i64, tx as i64],
            )?;
        }
        change.commit()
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
    fn a_new_database_is_closed_to_other_accounts() {
        use std::os::unix::fs::PermissionsExt;
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("u.db");
        Store::open(&path).unwrap();
        assert_eq!(std::fs::metadata(&path).unwrap().permissions().mode() & 0o027, 0);
    }

    #[test]
    fn adding_twice_sums_and_days_stay_separate() {
        let dir = tempfile::tempdir().unwrap();
        let store = Store::open(&dir.path().join("u.db")).unwrap();
        store.add("2026-12-25", 9, "firefox", &Origin::default(), 10, 1).unwrap();
        store.add("2026-12-25", 10, "firefox", &Origin::default(), 5, 2).unwrap();
        store.add("2026-12-26", 9, "firefox", &Origin::default(), 7, 3).unwrap();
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
        store.add("2026-12-26", 0, "firefox", &Origin::default(), 1, 1).unwrap();
        store.heartbeat(100).unwrap();
        store.heartbeat(200).unwrap();
        let reader = Connection::open_with_flags(&path, OpenFlags::SQLITE_OPEN_READ_ONLY).unwrap();
        assert_eq!(rows(&reader).len(), 1);
        let beats: (i64, i64) = reader
            .query_row("SELECT count(*), max(ts) FROM heartbeat", [], |r| Ok((r.get(0)?, r.get(1)?)))
            .unwrap();
        assert_eq!(beats, (1, 200));
    }

    fn hourly(conn: &Connection) -> Vec<(String, i64, String, i64, i64)> {
        let mut stmt = conn
            .prepare("SELECT day, hour, app, rx_bytes, tx_bytes FROM usage_hourly ORDER BY day, hour, app")
            .unwrap();
        stmt.query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?)))
            .unwrap()
            .map(|r| r.unwrap())
            .collect()
    }

    #[test]
    fn hours_are_kept_apart_and_summed() {
        let dir = tempfile::tempdir().unwrap();
        let store = Store::open(&dir.path().join("u.db")).unwrap();
        store.add("2026-12-26", 9, "firefox", &Origin::default(), 10, 1).unwrap();
        store.add("2026-12-26", 9, "firefox", &Origin::default(), 5, 2).unwrap();
        store.add("2026-12-26", 23, "firefox", &Origin::default(), 7, 3).unwrap();
        assert_eq!(
            hourly(&store.conn),
            vec![
                ("2026-12-26".into(), 9, "firefox".into(), 15, 3),
                ("2026-12-26".into(), 23, "firefox".into(), 7, 3),
            ]
        );
        assert_eq!(rows(&store.conn), vec![("2026-12-26".into(), "firefox".into(), 22, 6)]);
    }

    #[test]
    fn a_failed_hourly_write_leaves_the_day_total_alone() {
        let dir = tempfile::tempdir().unwrap();
        let store = Store::open(&dir.path().join("u.db")).unwrap();
        store.conn.execute_batch("DROP TABLE usage_hourly").unwrap();
        assert!(store.add("2026-12-26", 9, "firefox", &Origin::default(), 10, 1).is_err());
        assert_eq!(rows(&store.conn), vec![]);
    }

    #[test]
    fn an_older_database_gains_the_hourly_table_and_keeps_its_days() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("u.db");
        Connection::open(&path)
            .unwrap()
            .execute_batch(
                "CREATE TABLE usage (day TEXT NOT NULL, app TEXT NOT NULL, rx_bytes INTEGER NOT NULL,
                     tx_bytes INTEGER NOT NULL, PRIMARY KEY (day, app));
                 INSERT INTO usage VALUES ('2026-12-25', 'firefox', 10, 1);",
            )
            .unwrap();
        let store = Store::open(&path).unwrap();
        assert_eq!(rows(&store.conn).len(), 1);
        assert_eq!(hourly(&store.conn), vec![]);
    }

    #[test]
    fn details_are_kept_by_network_program_and_folder() {
        let dir = tempfile::tempdir().unwrap();
        let store = Store::open(&dir.path().join("u.db")).unwrap();
        let shop = Origin { network: "Office".into(), program: "/usr/bin/node".into(), folder: "/srv/shop".into(), unit: String::new(), local: false };
        let home = Origin { network: "Home".into(), ..shop.clone() };
        store.add("2026-12-26", 9, "node", &shop, 10, 1).unwrap();
        store.add("2026-12-26", 9, "node", &shop, 5, 1).unwrap();
        store.add("2026-12-26", 9, "node", &home, 3, 0).unwrap();
        let mut stmt = store.conn.prepare("SELECT network, folder, rx_bytes, tx_bytes FROM usage_detail ORDER BY network").unwrap();
        let got: Vec<(String, String, i64, i64)> = stmt
            .query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)))
            .unwrap()
            .map(Result::unwrap)
            .collect();
        assert_eq!(got, [("Home".into(), "/srv/shop".into(), 3, 0), ("Office".into(), "/srv/shop".into(), 15, 2)]);
        assert_eq!(rows(&store.conn), [("2026-12-26".into(), "node".into(), 18, 2)]);
    }

    #[test]
    fn local_traffic_is_also_kept_on_its_own() {
        let dir = tempfile::tempdir().unwrap();
        let store = Store::open(&dir.path().join("u.db")).unwrap();
        let away = Origin { network: "Office".into(), ..Origin::default() };
        let near = Origin { local: true, ..away.clone() };
        store.add("2026-12-26", 9, "firefox", &away, 10, 1).unwrap();
        store.add("2026-12-26", 9, "firefox", &near, 500, 2).unwrap();
        let sum = |table: &str| -> i64 {
            store.conn.query_row(&format!("SELECT sum(rx_bytes) FROM {table}"), [], |r| r.get(0)).unwrap()
        };
        assert_eq!((sum("usage"), sum("usage_detail"), sum("usage_local")), (510, 510, 500));
    }
}
