//! The user's settings file.

use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    /// Data allowance per billing period, counting every network.
    pub limit_bytes: Option<u64>,
    /// Allowances for single networks, by label.
    pub limits: BTreeMap<String, u64>,
    /// Day of the month the period starts on, 1 to 31.
    pub reset_day: u8,
    /// Names the user gave to networks, by connection name. Networks sharing
    /// one are counted together.
    pub network_labels: BTreeMap<String, String>,
    /// Names the user gave to apps, by the name they had. Apps given the same
    /// one are counted together.
    pub aliases: BTreeMap<String, String>,
    /// Apps no longer to be marked as new.
    pub known: BTreeSet<String>,
    /// Apps left out of lists. Their usage still counts in totals.
    pub hidden: BTreeSet<String>,
}

impl Default for Settings {
    fn default() -> Settings {
        Settings {
            limit_bytes: None,
            limits: BTreeMap::new(),
            reset_day: 1,
            network_labels: BTreeMap::new(),
            aliases: BTreeMap::new(),
            known: BTreeSet::new(),
            hidden: BTreeSet::new(),
        }
    }
}

impl Settings {
    fn tidied(self) -> Settings {
        Settings {
            // A limit of nothing means no limit.
            limit_bytes: self.limit_bytes.filter(|&n| n > 0),
            limits: self.limits.into_iter().filter(|&(_, n)| n > 0).collect(),
            reset_day: self.reset_day.clamp(1, 31),
            network_labels: named(self.network_labels),
            aliases: named(self.aliases).into_iter().filter(|(old, new)| old != new).collect(),
            known: self.known,
            hidden: self.hidden,
        }
    }
}

/// Trimmed, without the ones left blank.
fn named(map: BTreeMap<String, String>) -> BTreeMap<String, String> {
    map.into_iter()
        .map(|(key, name)| (key, name.trim().to_string()))
        .filter(|(_, name)| !name.is_empty())
        .collect()
}

/// A missing or damaged file gives the defaults.
pub fn load(path: &Path) -> Settings {
    fs::read_to_string(path)
        .ok()
        .and_then(|text| serde_json::from_str::<Settings>(&text).ok())
        .unwrap_or_default()
        .tidied()
}

pub fn save(path: &Path, settings: &Settings) -> Result<(), String> {
    let failed = |e: std::io::Error| format!("could not save {}: {e}", path.display());
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir).map_err(failed)?;
    }
    let text = serde_json::to_string_pretty(&settings.clone().tidied()).map_err(|e| e.to_string())?;
    // Written beside and renamed, so a reader never sees half of it.
    let next = path.with_extension("new");
    fs::write(&next, text).map_err(failed)?;
    fs::rename(next, path).map_err(failed)
}
