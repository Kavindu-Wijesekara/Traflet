//! App keys to the names and icons of the desktop's app entries.

use std::collections::HashMap;
use std::path::PathBuf;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {
    pub name: String,
    pub icon: Option<String>,
}

pub struct Names {
    entries: HashMap<String, Entry>,
    /// Lowercased ids and window classes, for keys that are not exactly an id.
    aliases: HashMap<String, Entry>,
}

impl Names {
    /// Earlier directories win, as in the XDG search order.
    pub fn load(dirs: &[PathBuf]) -> Names {
        let mut entries = HashMap::new();
        let mut aliases = HashMap::new();
        for dir in dirs {
            let Ok(files) = std::fs::read_dir(dir) else { continue };
            for path in files.flatten().map(|f| f.path()) {
                if path.extension().is_none_or(|e| e != "desktop") {
                    continue;
                }
                let Some(id) = path.file_stem().and_then(|s| s.to_str()) else { continue };
                if entries.contains_key(id) {
                    continue;
                }
                if let Some((entry, class)) = std::fs::read_to_string(&path).ok().and_then(|t| parse(&t)) {
                    for alias in [Some(id), class.as_deref()].into_iter().flatten() {
                        aliases.entry(alias.to_lowercase()).or_insert_with(|| entry.clone());
                    }
                    entries.insert(id.to_string(), entry);
                }
            }
        }
        Names { entries, aliases }
    }

    /// Whether the desktop has an app entry for this key.
    pub fn has(&self, key: &str) -> bool {
        self.entries.contains_key(key)
    }

    pub fn lookup(&self, key: &str) -> Entry {
        let group = match key {
            "updates" => Some(("Software updates", "system-software-update")),
            "system" => Some(("System services", "preferences-system")),
            "containers" => Some(("Containers", "application-x-executable")),
            "other" => Some(("Other", "application-x-executable")),
            _ => None,
        };
        if let Some((name, icon)) = group {
            return Entry { name: name.into(), icon: Some(icon.into()) };
        }
        // npm puts its whole command line in the process name.
        let key = match key.split_once(' ') {
            Some((tool @ ("npm" | "npx"), _)) => tool,
            _ => key,
        };
        // Node's main thread, recorded before the program name was used.
        let key = if key == "MainThread" { "node" } else { key };
        self.entries
            .get(key)
            .or_else(|| self.aliases.get(&key.to_lowercase()))
            .cloned()
            .unwrap_or_else(|| Entry { name: key.into(), icon: None })
    }
}

/// The entry, and the window class it declares.
fn parse(text: &str) -> Option<(Entry, Option<String>)> {
    let (mut name, mut icon, mut class, mut in_main) = (None, None, None, false);
    for line in text.lines() {
        if line.starts_with('[') {
            in_main = line.trim() == "[Desktop Entry]";
        } else if in_main {
            match line.split_once('=') {
                Some(("Name", v)) => name = Some(v.trim().to_string()),
                Some(("Icon", v)) => icon = Some(v.trim().to_string()),
                Some(("StartupWMClass", v)) => class = Some(v.trim().to_string()),
                _ => {}
            }
        }
    }
    Some((Entry { name: name?, icon }, class))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn name_and_icon_come_from_the_main_section_of_the_first_match() {
        let user = tempfile::tempdir().unwrap();
        let system = tempfile::tempdir().unwrap();
        std::fs::write(
            user.path().join("org.kde.dolphin.desktop"),
            "[Desktop Entry]\nName[de]=Delphin\nName=Dolphin\nIcon=system-file-manager\n\n[Desktop Action new]\nName=New Window\n",
        ).unwrap();
        std::fs::write(system.path().join("org.kde.dolphin.desktop"), "[Desktop Entry]\nName=Old\n").unwrap();
        let names = Names::load(&[user.path().into(), system.path().into()]);
        assert_eq!(
            names.lookup("org.kde.dolphin"),
            Entry { name: "Dolphin".into(), icon: Some("system-file-manager".into()) }
        );
    }

    #[test]
    fn group_keys_and_unknown_keys() {
        let names = Names::load(&[PathBuf::from("/nonexistent")]);
        assert_eq!(names.lookup("updates").name, "Software updates");
        assert_eq!(names.lookup("containers").name, "Containers");
        assert_eq!(names.lookup("system").name, "System services");
        assert_eq!(names.lookup("other").name, "Other");
        assert_eq!(names.lookup("dnf"), Entry { name: "dnf".into(), icon: None });
    }
}
