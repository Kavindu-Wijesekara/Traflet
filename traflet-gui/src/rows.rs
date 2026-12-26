//! The rows of the apps table: one per name a person sees.

use crate::data::AppUsage;
use crate::names::{Entry, Names};

#[derive(Debug, PartialEq, Eq)]
pub struct Row {
    pub entry: Entry,
    pub rx: u64,
    pub tx: u64,
}

/// Adds together keys that show the same name (one app can run under more than
/// one label), largest total first. `apps` must already be largest first, so
/// the biggest key's icon is the one kept.
pub fn by_name(apps: &[AppUsage], names: &Names) -> Vec<Row> {
    let mut rows: Vec<Row> = Vec::new();
    for app in apps {
        let entry = names.lookup(&app.app);
        match rows.iter_mut().find(|row| row.entry.name == entry.name) {
            Some(row) => {
                row.rx += app.rx;
                row.tx += app.tx;
            }
            None => rows.push(Row { entry, rx: app.rx, tx: app.tx }),
        }
    }
    rows.sort_by_key(|row| std::cmp::Reverse(row.rx + row.tx));
    rows
}

#[cfg(test)]
mod tests {
    use super::*;

    fn usage(app: &str, rx: u64, tx: u64) -> AppUsage {
        AppUsage { app: app.into(), rx, tx }
    }

    #[test]
    fn keys_with_the_same_name_are_added_and_reordered() {
        let dir = tempfile::tempdir().unwrap();
        for id in ["com.google.Chrome", "google-chrome"] {
            std::fs::write(dir.path().join(format!("{id}.desktop")), "[Desktop Entry]\nName=Google Chrome\nIcon=google-chrome\n").unwrap();
        }
        let names = Names::load(&[dir.path().into()]);
        let apps = [usage("code", 50, 5), usage("com.google.Chrome", 40, 4), usage("google-chrome", 30, 3)];
        let got: Vec<_> = by_name(&apps, &names).into_iter().map(|r| (r.entry.name, r.rx, r.tx)).collect();
        assert_eq!(got, [("Google Chrome".to_string(), 70, 7), ("code".to_string(), 50, 5)]);
    }
}
