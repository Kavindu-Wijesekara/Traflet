use std::fs::{self, Permissions};
use std::os::unix::fs::PermissionsExt;
use traflet_core::{CollectorState, Core, Paths};

#[test]
fn a_history_the_user_may_not_read_says_how_to_get_access() {
    let dir = tempfile::tempdir().unwrap();
    let closed = dir.path().join("closed");
    fs::create_dir(&closed).unwrap();
    let db = closed.join("usage.db");
    fs::write(&db, "").unwrap();
    fs::set_permissions(&closed, Permissions::from_mode(0o000)).unwrap();
    // Root reads it regardless, so there is nothing to check.
    if fs::metadata(&db).is_ok() {
        return;
    }
    let paths = Paths { db, live: dir.path().join("live.tsv"), settings: dir.path().join("settings.json") };
    let report = Core::new(paths).report("2026-12-26", "2026-12-26", 0);
    fs::set_permissions(&closed, Permissions::from_mode(0o755)).unwrap();

    assert_eq!(report.collector, CollectorState::Error);
    let message = report.error.unwrap();
    assert!(message.contains("usermod -aG traflet"), "{message}");
}
