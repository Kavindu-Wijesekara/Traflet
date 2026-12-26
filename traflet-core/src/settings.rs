//! The user's settings file.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    /// Data allowance per billing period.
    pub limit_bytes: Option<u64>,
    /// Day of the month the period starts on, 1 to 28.
    pub reset_day: u8,
    /// Names the user gave to networks, by connection name. Networks sharing
    /// one are counted together.
    pub network_labels: BTreeMap<String, String>,
}

impl Default for Settings {
    fn default() -> Settings {
        Settings { limit_bytes: None, reset_day: 1, network_labels: BTreeMap::new() }
    }
}

impl Settings {
    fn tidied(self) -> Settings {
        Settings {
            // A limit of nothing means no limit.
            limit_bytes: self.limit_bytes.filter(|&n| n > 0),
            reset_day: self.reset_day.clamp(1, 28),
            network_labels: self
                .network_labels
                .into_iter()
                .map(|(name, label)| (name, label.trim().to_string()))
                .filter(|(_, label)| !label.is_empty())
                .collect(),
        }
    }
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
