use traflet_core::*;
use rusqlite::Connection;
use std::path::PathBuf;
use tempfile::TempDir;

const OLD_SCHEMA: &str = "CREATE TABLE usage (day TEXT, app TEXT, rx_bytes INTEGER, tx_bytes INTEGER, PRIMARY KEY (day, app));
    CREATE TABLE heartbeat (id INTEGER PRIMARY KEY, ts INTEGER);";
const HOURLY_SCHEMA: &str = "CREATE TABLE usage_hourly (day TEXT, hour INTEGER, app TEXT, rx_bytes INTEGER, tx_bytes INTEGER,
    PRIMARY KEY (day, hour, app));";

fn paths(dir: &TempDir) -> Paths {
    Paths {
        db: dir.path().join("usage.db"),
        live: dir.path().join("live.tsv"),
        settings: dir.path().join("config/traflet/settings.json"),
    }
}

/// A core over an empty temporary folder, with two desktop entries that share
/// one display name.
fn empty() -> (TempDir, Core) {
    let dir = tempfile::tempdir().unwrap();
    let apps = dir.path().join("applications");
    std::fs::create_dir(&apps).unwrap();
    for id in ["com.google.Chrome", "google-chrome"] {
        std::fs::write(apps.join(format!("{id}.desktop")), "[Desktop Entry]\nName=Google Chrome\nIcon=google-chrome\n").unwrap();
    }
    let core = Core::with_app_dirs(paths(&dir), &[apps]);
    (dir, core)
}

fn sql(dir: &TempDir, text: &str) {
    Connection::open(dir.path().join("usage.db")).unwrap().execute_batch(text).unwrap();
}

fn filled() -> (TempDir, Core) {
    let (dir, core) = empty();
    sql(&dir, OLD_SCHEMA);
    sql(&dir, HOURLY_SCHEMA);
    sql(&dir, "INSERT INTO usage VALUES
            ('2026-12-23','code',1000,0),
            ('2026-12-24','code',50,5),
            ('2026-12-24','google-chrome',30,3),
            ('2026-12-26','com.google.Chrome',40,4),
            ('2026-12-26','code',10,1);
        INSERT INTO usage_hourly VALUES
            ('2026-12-26',0,'com.google.Chrome',15,1),
            ('2026-12-26',23,'com.google.Chrome',25,3),
            ('2026-12-26',23,'code',10,1);
        INSERT INTO heartbeat VALUES (1, 1000);");
    (dir, core)
}

fn day(day: &str, rx: u64, tx: u64) -> DayTotal {
    DayTotal { day: day.into(), rx, tx }
}

fn app(name: &str, icon: Option<&str>, rx: u64, tx: u64) -> AppTotal {
    AppTotal { name: name.into(), icon: icon.map(Into::into), rx, tx, fresh: false, hidden: false }
}

#[test]
fn a_report_fills_every_day_and_merges_names() {
    let (_dir, core) = filled();
    let report = core.report("2026-12-24", "2026-12-26", 1010);
    assert_eq!(report.collector, CollectorState::Ok);
    assert_eq!(report.error, None);
    assert_eq!((report.from.as_str(), report.to.as_str()), ("2026-12-24", "2026-12-26"));
    assert_eq!((report.rx, report.tx), (130, 13));
    assert_eq!(report.days, [day("2026-12-24", 80, 8), day("2026-12-25", 0, 0), day("2026-12-26", 50, 5)]);
    assert!(report.hours.is_empty(), "hours are for a single day");
    assert_eq!(report.apps, [app("Google Chrome", Some("google-chrome"), 70, 7), app("code", None, 60, 6)]);
}

#[test]
fn one_day_has_24_hours() {
    let (_dir, core) = filled();
    let report = core.report("2026-12-26", "2026-12-26", 1010);
    assert_eq!(report.hours.len(), 24);
    assert_eq!(report.hours[0], HourTotal { hour: 0, rx: 15, tx: 1 });
    assert_eq!(report.hours[1], HourTotal { hour: 1, rx: 0, tx: 0 });
    assert_eq!(report.hours[23], HourTotal { hour: 23, rx: 35, tx: 4 });
    // Recorded before hourly totals.
    assert!(core.report("2026-12-24", "2026-12-24", 1010).hours.is_empty());
}

#[test]
fn an_old_database_without_hours_still_reads() {
    let (dir, core) = empty();
    sql(&dir, OLD_SCHEMA);
    sql(&dir, "INSERT INTO usage VALUES ('2026-12-26','code',10,1);");
    let report = core.report("2026-12-26", "2026-12-26", 1010);
    // No heartbeat row either.
    assert_eq!(report.collector, CollectorState::Stopped);
    assert_eq!((report.rx, report.tx), (10, 1));
    assert!(report.hours.is_empty());
    assert!(core.app_history("code", "2026-12-26", "2026-12-26").unwrap().hours.is_empty());
}

#[test]
fn collector_states() {
    let (dir, core) = filled();
    assert_eq!(core.report("2026-12-26", "2026-12-26", 1120).collector, CollectorState::Ok);
    assert_eq!(core.report("2026-12-26", "2026-12-26", 1121).collector, CollectorState::Stopped);

    std::fs::write(dir.path().join("usage.db"), b"this is not a database, not even close").unwrap();
    let broken = core.report("2026-12-26", "2026-12-26", 1010);
    assert_eq!(broken.collector, CollectorState::Error);
    assert!(broken.error.is_some());
    assert_eq!(broken.days, [day("2026-12-26", 0, 0)]);

    std::fs::remove_file(dir.path().join("usage.db")).unwrap();
    let never = core.report("2026-12-25", "2026-12-26", 1010);
    assert_eq!(never.collector, CollectorState::NeverRan);
    assert_eq!(never.error, None);
    assert_eq!(never.days.len(), 2);
    assert!(never.apps.is_empty());
    assert!(!dir.path().join("usage.db").exists(), "reading must not create it");
}

#[test]
fn bad_ranges_are_errors() {
    let (_dir, core) = filled();
    for (from, to) in [("2026-12-26", "2026-12-24"), ("yesterday", "2026-12-26"), ("0001-01-01", "9999-12-31")] {
        let report = core.report(from, to, 1010);
        assert_eq!(report.collector, CollectorState::Error, "{from} {to}");
        assert!(report.days.is_empty());
        assert!(core.app_history("code", from, to).is_err());
        assert!(core.export_csv(from, to).is_err());
    }
    // Loose spelling is tidied, so that it compares correctly in the database.
    assert_eq!(core.report("2026-12-4", "2026-12-26", 1010).from, "2026-12-04");
}

#[test]
fn an_apps_history_covers_all_its_keys() {
    let (dir, core) = filled();
    let history = core.app_history("Google Chrome", "2026-12-24", "2026-12-26").unwrap();
    assert_eq!(history.name, "Google Chrome");
    assert_eq!(history.days, [day("2026-12-24", 30, 3), day("2026-12-25", 0, 0), day("2026-12-26", 40, 4)]);
    assert!(history.hours.is_empty());
    let one = core.app_history("Google Chrome", "2026-12-26", "2026-12-26").unwrap();
    assert_eq!(one.hours.len(), 24);
    assert_eq!(one.hours[23], HourTotal { hour: 23, rx: 25, tx: 3 });

    std::fs::remove_file(dir.path().join("usage.db")).unwrap();
    assert_eq!(core.app_history("code", "2026-12-26", "2026-12-26").unwrap().days, [day("2026-12-26", 0, 0)]);
}

#[test]
fn live_speeds_are_merged_and_stop_when_stale() {
    let (dir, core) = filled();
    assert_eq!(core.live(99_000), None);
    std::fs::write(
        dir.path().join("live.tsv"),
        "98000\t2000\tgoogle-chrome\t2000\t0\n98000\t2000\tcom.google.Chrome\t2000\t200\n98000\t2000\tcode\t6000\t0\n",
    )
    .unwrap();
    let live = core.live(99_000).unwrap();
    assert_eq!(live.points, [Point { age_ms: 1000, down: 5000.0, up: 100.0 }]);
    assert_eq!(live.apps, [
        AppSpeed { name: "code".into(), icon: None, down: 3000.0, up: 0.0 },
        AppSpeed { name: "Google Chrome".into(), icon: Some("google-chrome".into()), down: 2000.0, up: 100.0 },
    ]);
    assert_eq!(core.live(120_000), None);
}

#[test]
fn settings_default_clamp_and_round_trip() {
    let (dir, core) = empty();
    let default = Settings::default();
    assert_eq!(core.settings(), default);
    core.save_settings(&Settings { limit_bytes: Some(5_000), reset_day: 40, ..Settings::default() }).unwrap();
    assert_eq!(core.settings(), Settings { limit_bytes: Some(5_000), reset_day: 31, ..Settings::default() });
    let file = paths(&dir).settings;
    std::fs::write(&file, r#"{"reset_day":0}"#).unwrap();
    assert_eq!(core.settings(), default);
    std::fs::write(&file, r#"{"limit_bytes":0}"#).unwrap();
    assert_eq!(core.settings(), default);
    std::fs::write(&file, "nonsense").unwrap();
    assert_eq!(core.settings(), default);
}

#[test]
fn a_plan_runs_from_the_reset_day() {
    let (dir, core) = filled();
    core.save_settings(&Settings { limit_bytes: Some(10_000), reset_day: 24, ..Settings::default() }).unwrap();
    // 24th to the 26th: 3 of 31 days, 143 bytes.
    assert_eq!(core.plan("2026-12-26").unwrap(), Plan { network: None,
        limit_bytes: Some(10_000),
        used: 143,
        period_start: "2026-12-24".into(),
        period_end: "2027-01-23".into(),
        projected: 143 * 31 / 3,
    });
    core.save_settings(&Settings { limit_bytes: None, reset_day: 27, ..Settings::default() }).unwrap();
    let plan = core.plan("2026-12-26").unwrap();
    assert_eq!((plan.period_start.as_str(), plan.period_end.as_str()), ("2026-11-27", "2026-12-26"));
    assert_eq!(plan.used, 1143);
    core.save_settings(&Settings { limit_bytes: None, reset_day: 15, ..Settings::default() }).unwrap();
    let plan = core.plan("2027-01-03").unwrap();
    assert_eq!((plan.period_start.as_str(), plan.period_end.as_str()), ("2026-12-15", "2027-01-14"));
    assert!(core.plan("soon").is_err());
    std::fs::remove_file(dir.path().join("usage.db")).unwrap();
    assert_eq!(core.plan("2026-12-26").unwrap().used, 0);
}

#[test]
fn csv_is_quoted_and_cannot_start_a_formula() {
    let (dir, core) = filled();
    assert_eq!(
        core.export_csv("2026-12-24", "2026-12-26").unwrap(),
        "day,app,download_bytes,upload_bytes\n\
         2026-12-24,Google Chrome,30,3\n\
         2026-12-24,code,50,5\n\
         2026-12-26,Google Chrome,40,4\n\
         2026-12-26,code,10,1\n"
    );
    sql(&dir, "INSERT INTO usage VALUES ('2026-12-20','=1+1',1,0), ('2026-12-20','+a',1,0), ('2026-12-20','-b',1,0),
        ('2026-12-20','@c',1,0), ('2026-12-20','say \"hi\", ok',1,0);");
    let csv = core.export_csv("2026-12-20", "2026-12-20").unwrap();
    for line in ["2026-12-20,'=1+1,1,0", "2026-12-20,'+a,1,0", "2026-12-20,'-b,1,0", "2026-12-20,'@c,1,0", "2026-12-20,\"say \"\"hi\"\", ok\",1,0"] {
        assert!(csv.lines().any(|l| l == line), "missing {line} in {csv}");
    }
}

#[test]
fn icons_given_as_paths_must_be_images_that_exist() {
    let (dir, core) = empty();
    let icon = dir.path().join("a.png");
    std::fs::write(&icon, "x").unwrap();
    std::fs::write(dir.path().join("secret.txt"), "x").unwrap();
    assert_eq!(core.icon_path(icon.to_str().unwrap(), false), Some(icon.clone()));
    assert_eq!(core.icon_path(dir.path().join("secret.txt").to_str().unwrap(), false), None);
    assert_eq!(core.icon_path("/nonexistent/a.png", true), None);
    assert_eq!(core.icon_path("no-such-icon-anywhere-traflet", true), None::<PathBuf>);
}

#[test]
fn status_gathers_what_the_widget_shows() {
    let (dir, core) = filled();
    let mut feed = String::from("96000\t2000\tcode\t2\t0\n98000\t2000\tcode\t6000\t200\n");
    for n in 0..6 {
        feed += &format!("98000\t2000\tapp{n}\t2\t0\n");
    }
    std::fs::write(dir.path().join("live.tsv"), feed).unwrap();
    let status = core.status("2026-12-26", 99_000);
    assert_eq!(status.collector, CollectorState::Ok);
    assert_eq!((status.down, status.up), (3006.0, 100.0));
    assert_eq!(status.points.len(), 2);
    assert_eq!(status.now.len(), 5);
    assert_eq!(status.now[0].name, "code");
    assert_eq!((status.today_rx, status.today_tx), (50, 5));
    assert_eq!(status.today, [app("Google Chrome", Some("google-chrome"), 40, 4), app("code", None, 10, 1)]);
    assert_eq!(status.plan, None);

    core.save_settings(&Settings { limit_bytes: Some(10), reset_day: 1, ..Settings::default() }).unwrap();
    assert_eq!(core.status("2026-12-26", 99_000).plan.unwrap().used, 1143);

    let later = core.status("2026-12-26", 2_000_000);
    assert_eq!(later.collector, CollectorState::Stopped);
    assert_eq!((later.down, later.up), (0.0, 0.0));
    assert!(later.points.is_empty() && later.now.is_empty());
    assert_eq!(later.today_rx, 50);

    std::fs::remove_file(dir.path().join("usage.db")).unwrap();
    let never = core.status("2026-12-26", 2_000_000);
    assert_eq!(never.collector, CollectorState::NeverRan);
    assert_eq!(never.today_rx, 0);
    // A limit is set, so there is still a plan, with nothing used.
    assert_eq!(never.plan.unwrap().used, 0);
}

#[test]
fn output_is_snake_case_json() {
    let (_dir, core) = empty();
    let json = serde_json::to_string(&core.status("2026-12-26", 0)).unwrap();
    assert_eq!(
        json,
        r#"{"collector":"never_ran","down":0.0,"up":0.0,"points":[],"now":[],"today_rx":0,"today_tx":0,"today":[],"plan":null}"#
    );
}
