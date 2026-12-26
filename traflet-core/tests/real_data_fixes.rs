use traflet_core::{Core, Paths};

fn core(dir: &std::path::Path, rows: &str) -> Core {
    let db = dir.join("usage.db");
    rusqlite::Connection::open(&db)
        .unwrap()
        .execute_batch(&format!(
            "CREATE TABLE usage (day TEXT, app TEXT, rx_bytes INTEGER, tx_bytes INTEGER, PRIMARY KEY (day, app));
             CREATE TABLE heartbeat (id INTEGER PRIMARY KEY, ts INTEGER);
             INSERT INTO usage VALUES {rows};"
        ))
        .unwrap();
    let paths = Paths { db, live: dir.join("live.tsv"), settings: dir.join("settings.json") };
    Core::with_app_dirs(paths, &[])
}

#[test]
fn forecast_averages_over_recorded_days_only() {
    let dir = tempfile::tempdir().unwrap();
    let plan = core(dir.path(), "('2026-12-26','a',1000,0)").plan("2026-12-26").unwrap();
    // 1000 so far, then five more days at 1000 a day.
    assert_eq!(plan.projected, 6000);
}

#[test]
fn npm_command_lines_are_one_app() {
    let dir = tempfile::tempdir().unwrap();
    let report = core(dir.path(), "('2026-12-26','npm install sve',5,0), ('2026-12-26','npm view vite v',3,0), ('2026-12-26','HTTP Client',1,0)")
        .report("2026-12-26", "2026-12-26", 0);
    let apps: Vec<_> = report.apps.iter().map(|a| (a.name.as_str(), a.rx)).collect();
    assert_eq!(apps, [("npm", 8), ("HTTP Client", 1)]);
}
