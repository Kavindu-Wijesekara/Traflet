use traflet_core::*;
use rusqlite::Connection;
use tempfile::TempDir;

/// One day before networks were recorded (the 25th) and one after. On the 26th,
/// 5 bytes of node were counted before the upgrade, the rest has detail.
fn filled() -> (TempDir, Core) {
    let dir = tempfile::tempdir().unwrap();
    let paths = Paths {
        db: dir.path().join("usage.db"),
        live: dir.path().join("live.tsv"),
        settings: dir.path().join("settings.json"),
    };
    Connection::open(&paths.db)
        .unwrap()
        .execute_batch(
            "CREATE TABLE usage (day TEXT, app TEXT, rx_bytes INTEGER, tx_bytes INTEGER);
             CREATE TABLE usage_hourly (day TEXT, hour INTEGER, app TEXT, rx_bytes INTEGER, tx_bytes INTEGER);
             CREATE TABLE usage_detail (day TEXT, hour INTEGER, app TEXT, network TEXT, program TEXT, folder TEXT,
                 unit TEXT, rx_bytes INTEGER, tx_bytes INTEGER);
             CREATE TABLE heartbeat (id INTEGER PRIMARY KEY, ts INTEGER);
             INSERT INTO heartbeat VALUES (1, 1000);
             INSERT INTO usage VALUES ('2026-12-25','node',100,10), ('2026-12-26','node',65,6),
                 ('2026-12-26','system',7,0);
             INSERT INTO usage_hourly VALUES ('2026-12-25',9,'node',100,10), ('2026-12-26',9,'node',65,6),
                 ('2026-12-26',14,'system',7,0);
             INSERT INTO usage_detail VALUES
                 ('2026-12-26',9,'node','Cafe 5G','/usr/bin/node','/srv/shop','',40,4),
                 ('2026-12-26',9,'node','A home','/usr/bin/node','/srv/blog','',20,1),
                 ('2026-12-26',14,'system','Cafe','','','cups.service',7,0);",
        )
        .unwrap();
    let core = Core::with_app_dirs(paths, &[]);
    let labels = [("Cafe 5G", "Office"), ("Cafe", "Office"), ("A home", "Home")];
    core.save_settings(&Settings {
        network_labels: labels.iter().map(|(n, l)| (n.to_string(), l.to_string())).collect(),
        ..Settings::default()
    })
    .unwrap();
    (dir, core)
}

fn on(label: &str) -> Filter {
    Filter { network: Some(label.into()), traffic: Traffic::All }
}

fn net(label: &str, rx: u64, tx: u64) -> NetworkTotal {
    NetworkTotal { label: label.into(), rx, tx }
}

#[test]
fn networks_are_listed_by_label_with_the_rest_not_recorded() {
    let (_dir, core) = filled();
    assert_eq!(
        core.networks("2026-12-25", "2026-12-26").unwrap(),
        [net("Office", 47, 4), net("Home", 20, 1), net(NOT_RECORDED, 105, 11)]
    );
    assert_eq!(core.known_networks().unwrap(), ["A home", "Cafe", "Cafe 5G"]);
}

#[test]
fn a_report_can_be_limited_to_one_label() {
    let (_dir, core) = filled();
    let office = core.report_on("2026-12-26", "2026-12-26", &on("Office"), 1010);
    assert_eq!((office.rx, office.tx), (47, 4));
    assert_eq!(office.days, [DayTotal { day: "2026-12-26".into(), rx: 47, tx: 4 }]);
    assert_eq!((office.hours[9].rx, office.hours[14].rx), (40, 7));
    assert_eq!(office.apps.iter().map(|a| a.name.as_str()).collect::<Vec<_>>(), ["node", "System services"]);
}

#[test]
fn usage_without_detail_is_what_is_left_over() {
    let (_dir, core) = filled();
    let rest = core.report_on("2026-12-26", "2026-12-26", &on(NOT_RECORDED), 1010);
    assert_eq!((rest.rx, rest.tx), (5, 1));
    assert_eq!((rest.hours[9].rx, rest.hours[14].rx), (5, 0));
    assert_eq!(rest.apps.len(), 1);
}

#[test]
fn one_apps_history_and_the_export_follow_the_filter() {
    let (_dir, core) = filled();
    let history = core.app_history_on("node", "2026-12-25", "2026-12-26", &on("Home")).unwrap();
    assert_eq!(history.days.iter().map(|d| d.rx).collect::<Vec<_>>(), [0, 20]);
    let csv = core.export_csv_on("2026-12-26", "2026-12-26", &on("Home")).unwrap();
    assert_eq!(csv, "day,app,download_bytes,upload_bytes\n2026-12-26,node,20,1\n");
}

#[test]
fn details_say_where_an_app_ran() {
    let (_dir, core) = filled();
    let node = core.app_details("node", "2026-12-26", "2026-12-26", &Filter::default()).unwrap();
    assert_eq!(node.networks, [net("Office", 40, 4), net("Home", 20, 1), net(NOT_RECORDED, 5, 1)]);
    assert_eq!(node.hours[9].rx, 65);
    let place = |folder: &str, rx, tx| Place {
        program: "/usr/bin/node".into(),
        folder: folder.into(),
        unit: String::new(),
        rx,
        tx,
    };
    assert_eq!(node.places, [place("/srv/shop", 40, 4), place("/srv/blog", 20, 1)]);
    assert_eq!((node.first_day.as_deref(), node.last_day.as_deref()), (Some("2026-12-25"), Some("2026-12-26")));

    let system = core.app_details("System services", "2026-12-26", "2026-12-26", &on("Office")).unwrap();
    assert_eq!(system.places[0].unit, "cups.service");
    assert_eq!(system.networks, [net("Office", 7, 0)]);
}

#[test]
fn a_database_from_before_has_nothing_recorded_by_network() {
    let (dir, core) = filled();
    Connection::open(dir.path().join("usage.db")).unwrap().execute_batch("DROP TABLE usage_detail").unwrap();
    assert_eq!(core.networks("2026-12-26", "2026-12-26").unwrap(), [net(NOT_RECORDED, 72, 6)]);
    assert!(core.known_networks().unwrap().is_empty());
    assert!(core.app_details("node", "2026-12-26", "2026-12-26", &Filter::default()).unwrap().places.is_empty());
}

#[test]
fn old_node_entries_show_as_node() {
    let (dir, core) = filled();
    Connection::open(dir.path().join("usage.db"))
        .unwrap()
        .execute_batch("INSERT INTO usage VALUES ('2026-12-26','MainThread',1,0)")
        .unwrap();
    let report = core.report("2026-12-26", "2026-12-26", 1010);
    assert_eq!(report.apps[0].name, "node");
    assert_eq!(report.apps[0].rx, 66);
}
