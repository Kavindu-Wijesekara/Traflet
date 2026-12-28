use traflet_core::*;
use rusqlite::Connection;
use tempfile::TempDir;

/// Noon UTC on 2026-12-26.
const NOW: u64 = 1_798_286_400;

/// firefox has run since the 1st. "npm i vite" and "npm view x" are new on the
/// 26th. Of firefox's 100 bytes on the 26th, 30 stayed local.
fn filled() -> (TempDir, Core) {
    let dir = tempfile::tempdir().unwrap();
    let paths = Paths {
        db: dir.path().join("usage.db"),
        live: dir.path().join("live.tsv"),
        settings: dir.path().join("settings.json"),
    };
    let detail = "(day TEXT, hour INTEGER, app TEXT, network TEXT, program TEXT, folder TEXT, unit TEXT,
                   rx_bytes INTEGER, tx_bytes INTEGER)";
    Connection::open(&paths.db)
        .unwrap()
        .execute_batch(&format!(
            "CREATE TABLE usage (day TEXT, app TEXT, rx_bytes INTEGER, tx_bytes INTEGER);
             CREATE TABLE usage_hourly (day TEXT, hour INTEGER, app TEXT, rx_bytes INTEGER, tx_bytes INTEGER);
             CREATE TABLE usage_detail {detail};
             CREATE TABLE usage_local {detail};
             CREATE TABLE heartbeat (id INTEGER PRIMARY KEY, ts INTEGER);
             INSERT INTO heartbeat VALUES (1, {NOW});
             INSERT INTO usage VALUES ('2026-12-01','firefox',1,0), ('2026-12-26','firefox',100,0),
                 ('2026-12-26','npm i vite',20,0), ('2026-12-26','npm view x',5,0);
             INSERT INTO usage_hourly VALUES ('2026-12-26',9,'firefox',60,0), ('2026-12-26',14,'firefox',40,0),
                 ('2026-12-26',14,'npm i vite',20,0), ('2026-12-26',14,'npm view x',5,0);
             INSERT INTO usage_detail VALUES ('2026-12-26',9,'firefox','Wifi','/usr/bin/firefox','/','',60,0),
                 ('2026-12-26',14,'firefox','Wifi','/usr/bin/firefox','/','',40,0);
             INSERT INTO usage_local VALUES ('2026-12-26',9,'firefox','Wifi','/usr/bin/firefox','/','',30,0);"
        ))
        .unwrap();
    (dir, Core::with_app_dirs(paths, &[]))
}

fn only(traffic: Traffic) -> Filter {
    Filter { network: None, traffic }
}

fn names(apps: &[AppTotal]) -> Vec<&str> {
    apps.iter().map(|a| a.name.as_str()).collect()
}

#[test]
fn traffic_splits_into_local_and_the_rest() {
    let (_dir, core) = filled();
    let report = |t| core.report_on("2026-12-26", "2026-12-26", &only(t), NOW);
    assert_eq!(report(Traffic::All).rx, 125);
    // Usage with no detail recorded counts as internet.
    assert_eq!(report(Traffic::Internet).rx, 95);
    assert_eq!(report(Traffic::Local).rx, 30);
    assert_eq!(report(Traffic::Internet).hours[9].rx, 30);
    let details = core.app_details("firefox", "2026-12-26", "2026-12-26", &only(Traffic::Internet)).unwrap();
    assert_eq!(details.places[0].rx, 70);
    assert_eq!(details.networks, [NetworkTotal { label: "Wifi".into(), rx: 70, tx: 0 }]);
}

#[test]
fn the_monthly_limit_leaves_local_traffic_out() {
    let (_dir, core) = filled();
    assert_eq!(core.plan("2026-12-26").unwrap().used, 96);
}

#[test]
fn an_hour_lists_who_used_it() {
    let (_dir, core) = filled();
    let apps = core.hour_apps("2026-12-26", 14, &Filter::default()).unwrap();
    assert_eq!(names(&apps), ["firefox", "npm"]);
    assert_eq!((apps[0].rx, apps[1].rx), (40, 25));
    assert_eq!(core.hour_apps("2026-12-26", 9, &only(Traffic::Local)).unwrap()[0].rx, 30);
}

#[test]
fn renaming_merges_and_can_be_undone() {
    let (_dir, core) = filled();
    let today = || core.report("2026-12-26", "2026-12-26", NOW).apps;
    core.rename("npm", "Tools").unwrap();
    core.rename("firefox", "Tools").unwrap();
    assert_eq!(names(&today()), ["Tools"]);
    assert_eq!(today()[0].rx, 125);
    // Renaming the merged entry moves everything in it.
    core.rename("Tools", "Work").unwrap();
    assert_eq!(names(&today()), ["Work"]);
    let details = core.app_details("Work", "2026-12-26", "2026-12-26", &Filter::default()).unwrap();
    assert_eq!(details.renamed_from, ["firefox", "npm"]);
    core.rename("Work", "").unwrap();
    assert_eq!(names(&today()), ["firefox", "npm"]);
}

#[test]
fn recent_arrivals_are_new_until_marked_known() {
    let (_dir, core) = filled();
    let apps = || core.report("2026-12-26", "2026-12-26", NOW).apps;
    assert_eq!(apps().iter().map(|a| a.fresh).collect::<Vec<_>>(), [false, true]);
    core.set_known("npm", true).unwrap();
    assert!(!apps()[1].fresh);
    // Eight days on it is no longer new anyway.
    core.set_known("npm", false).unwrap();
    assert!(!core.report("2026-12-26", "2026-12-26", NOW + 8 * 86_400).apps[1].fresh);
}

#[test]
fn hidden_apps_still_count_but_leave_the_widgets_lists() {
    let (_dir, core) = filled();
    core.set_hidden("firefox", true).unwrap();
    let report = core.report("2026-12-26", "2026-12-26", NOW);
    assert_eq!(report.rx, 125);
    assert!(report.apps[0].hidden);
    assert_eq!(names(&core.status("2026-12-26", NOW * 1000).today), ["npm"]);
}

#[test]
fn the_live_log_gives_only_readings_after_the_one_already_seen() {
    let (dir, core) = filled();
    std::fs::write(
        dir.path().join("live.tsv"),
        "1000\t2000\tfirefox\t10\t1\n3000\t2000\tnpm i vite\t4\t0\n3000\t2000\tnpm view x\t1\t0\n5000\t2000\t\t0\t0\n",
    )
    .unwrap();
    let ticks = core.ticks(1000);
    assert_eq!(ticks.iter().map(|t| (t.at_ms, t.dur_ms, t.apps.len())).collect::<Vec<_>>(), [(3000, 2000, 1), (5000, 2000, 0)]);
    assert_eq!((ticks[0].apps[0].name.as_str(), ticks[0].apps[0].rx), ("npm", 5));
}

#[test]
fn a_limit_counts_only_its_own_networks_internet_traffic() {
    let (dir, core) = filled();
    Connection::open(dir.path().join("usage.db"))
        .unwrap()
        .execute_batch(
            "INSERT INTO usage VALUES ('2026-12-26','firefox',500,0);
             INSERT INTO usage_detail VALUES ('2026-12-26',9,'firefox','Home 5G','/usr/bin/firefox','/','',500,0);",
        )
        .unwrap();
    let home = |limit| Settings {
        network_labels: [("Home 5G".to_string(), "Home".to_string())].into(),
        limits: [("Home".to_string(), limit)].into(),
        ..Settings::default()
    };
    core.save_settings(&home(1000)).unwrap();
    // The office traffic on "Wifi" is unlimited, and no other limit is set.
    let plans = core.plans("2026-12-26").unwrap();
    assert_eq!(plans.len(), 1);
    assert_eq!((plans[0].network.as_deref(), plans[0].used, plans[0].limit_bytes), (Some("Home"), 500, Some(1000)));

    core.save_settings(&Settings { limit_bytes: Some(100_000), ..home(1000) }).unwrap();
    let plans = core.plans("2026-12-26").unwrap();
    assert_eq!(plans.iter().map(|p| p.network.as_deref()).collect::<Vec<_>>(), [None, Some("Home")]);
    // The widget has room for one: the limit closest to running out.
    assert_eq!(core.status("2026-12-26", NOW * 1000).plan.unwrap().network.as_deref(), Some("Home"));

    core.save_settings(&home(0)).unwrap();
    let plans = core.plans("2026-12-26").unwrap();
    assert_eq!((plans.len(), plans[0].limit_bytes, plans[0].network.as_deref()), (1, None, None));
}

#[test]
fn a_period_can_start_on_any_day_and_uses_the_months_last_when_shorter() {
    let (_dir, core) = filled();
    core.save_settings(&Settings { reset_day: 31, ..Settings::default() }).unwrap();
    assert_eq!(core.settings().reset_day, 31);
    let period = |today: &str| {
        let plan = core.plan(today).unwrap();
        (plan.period_start, plan.period_end)
    };
    let is = |start: &str, end: &str| (start.to_string(), end.to_string());
    assert_eq!(period("2026-01-31"), is("2026-01-31", "2026-02-27"));
    assert_eq!(period("2026-02-27"), is("2026-01-31", "2026-02-27"));
    assert_eq!(period("2026-02-28"), is("2026-02-28", "2026-03-30"));
    assert_eq!(period("2026-04-30"), is("2026-04-30", "2026-05-30"));
    // A leap year, and across the new year.
    assert_eq!(period("2028-02-29"), is("2028-02-29", "2028-03-30"));
    assert_eq!(period("2027-01-05"), is("2026-12-31", "2027-01-30"));
}

#[test]
fn an_updater_lumped_under_other_is_moved_out_of_its_totals() {
    let dir = tempfile::tempdir().unwrap();
    let db = dir.path().join("usage.db");
    rusqlite::Connection::open(&db)
        .unwrap()
        .execute_batch(
            "CREATE TABLE usage (day TEXT, app TEXT, rx_bytes INT, tx_bytes INT);
             CREATE TABLE usage_detail (day TEXT, hour INT, app TEXT, network TEXT, program TEXT, folder TEXT,
                 unit TEXT, rx_bytes INT, tx_bytes INT);
             CREATE TABLE heartbeat (ts INT);
             INSERT INTO usage VALUES ('2026-12-26','other',100,10);
             INSERT INTO usage_detail VALUES ('2026-12-26',9,'other','Wifi','/usr/bin/dnf5','/','session-c3.scope',70,7);",
        )
        .unwrap();
    let paths = Paths { db, live: dir.path().join("live.tsv"), settings: dir.path().join("settings.json") };
    let report = Core::with_app_dirs(paths, &[]).report("2026-12-26", "2026-12-26", 0);

    let apps: Vec<_> = report.apps.iter().map(|a| (a.name.as_str(), a.rx, a.tx)).collect();
    assert_eq!(apps, [("Software updates", 70, 7), ("Other", 30, 3)]);
    assert_eq!((report.rx, report.tx), (100, 10));
}
