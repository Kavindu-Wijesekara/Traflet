//! Decides which recorded entries are the same thing. It runs on reading and
//! never rewrites what was recorded, so a better rule also fixes past days.

use rusqlite::functions::FunctionFlags;
use rusqlite::{Connection, Result};
use std::collections::HashMap;
use std::path::Path;
use std::sync::Arc;

/// Keys that hold several unrelated programs.
const LUMPED: &[&str] = &["system", "other"];

/// Package managers and their helpers.
const UPDATERS: &[&str] = &[
    "apt", "apt-get", "aptitude", "dnf", "dnf-3", "dnf5", "flatpak", "flatpak-system-helper", "pacman", "paru", "yay",
    "zypper",
];

/// Programs that run other people's code, so sharing one says nothing.
const RUNTIMES: &[&str] = &["bash", "bun", "deno", "java", "node", "perl", "ruby", "sh", "zsh"];

#[derive(Default)]
pub struct Resolver {
    /// Key to the key it is shown under.
    merges: HashMap<String, String>,
}

fn file_name(path: &str) -> &str {
    Path::new(path).file_name().and_then(|n| n.to_str()).unwrap_or("")
}

fn known(name: &str) -> Option<&'static str> {
    if UPDATERS.contains(&name) {
        Some("updates")
    } else if name == "pasta" || name.starts_with("pasta.") || name == "slirp4netns" || name == "rootlessport" {
        Some("containers")
    } else {
        None
    }
}

/// What a fixed rule says an entry is. Only lumped keys are judged by their
/// program or unit, so that the daily totals, which have neither, agree.
fn rule(app: &str, program: &str, unit: &str) -> Option<&'static str> {
    if !LUMPED.contains(&app) {
        return known(app);
    }
    if unit == "container" {
        return Some("containers");
    }
    // apt downloads through helpers named after the protocol.
    if program.starts_with("/usr/lib/apt/") {
        return Some("updates");
    }
    known(file_name(program))
}

/// Whether two keys running this file are surely the same app.
fn identifies(program: &str) -> bool {
    let name = file_name(program);
    !name.is_empty()
        // Flatpak apps see their own "/app", where paths repeat between apps.
        && !program.starts_with("/app/")
        && !RUNTIMES.contains(&name)
        && !name.starts_with("python")
        && !name.starts_with("electron")
}

impl Resolver {
    /// Keys whose traffic mostly came from the same program file are merged,
    /// under one the desktop knows if there is one, else the biggest.
    pub fn learn(conn: &Connection, on_desktop: impl Fn(&str) -> bool) -> Result<Resolver> {
        let detailed = conn
            .prepare("SELECT 1 FROM sqlite_master WHERE name = 'usage_detail'")?
            .exists([])?;
        if !detailed {
            return Ok(Resolver::default());
        }
        let rows: Vec<(String, String, i64)> = conn
            .prepare("SELECT app, program, SUM(rx_bytes + tx_bytes) FROM main.usage_detail GROUP BY app, program")?
            .query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))?
            .collect::<Result<_>>()?;
        Ok(Resolver::from_rows(&rows, on_desktop))
    }

    fn from_rows(rows: &[(String, String, i64)], on_desktop: impl Fn(&str) -> bool) -> Resolver {
        // Each key's main program, and all the key's bytes.
        let mut keys: HashMap<&str, (&str, i64, i64)> = HashMap::new();
        for (app, program, bytes) in rows {
            if LUMPED.contains(&app.as_str()) || app == "updates" || app == "containers" || known(app).is_some() {
                continue;
            }
            let key = keys.entry(app).or_insert((program, 0, 0));
            if *bytes > key.1 {
                (key.0, key.1) = (program, *bytes);
            }
            key.2 += bytes;
        }
        let mut programs: HashMap<&str, Vec<(bool, i64, &str)>> = HashMap::new();
        for (app, (program, _, total)) in keys {
            if identifies(program) {
                programs.entry(program).or_default().push((on_desktop(app), total, app));
            }
        }
        let mut merges = HashMap::new();
        for mut same in programs.into_values() {
            same.sort();
            let Some((_, _, winner)) = same.pop() else { continue };
            merges.extend(same.into_iter().map(|(_, _, app)| (app.to_string(), winner.to_string())));
        }
        Resolver { merges }
    }

    /// The key to show an entry under. `program` and `unit` may be empty.
    pub fn key<'a>(&'a self, app: &'a str, program: &str, unit: &str) -> &'a str {
        rule(app, program, unit).or_else(|| self.merges.get(app).map(String::as_str)).unwrap_or(app)
    }

    /// Puts temporary views in front of the tables, so that every query on this
    /// connection sees the resolved keys.
    pub fn apply(self: Arc<Self>, conn: &Connection) -> Result<()> {
        let flags = FunctionFlags::SQLITE_UTF8 | FunctionFlags::SQLITE_DETERMINISTIC;
        conn.create_scalar_function("resolve", 3, flags, move |ctx| {
            let (app, program, unit): (String, String, String) = (ctx.get(0)?, ctx.get(1)?, ctx.get(2)?);
            Ok(self.key(&app, &program, &unit).to_string())
        })?;
        let tables: Vec<String> = conn
            .prepare("SELECT name FROM main.sqlite_master WHERE type = 'table'")?
            .query_map([], |r| r.get(0))?
            .collect::<Result<_>>()?;
        let has = |name: &str| tables.iter().any(|t| t == name);
        // Totals have no program, so what was moved out of a lumped key is
        // taken from the detailed rows: added to the new key, taken off the old.
        for (table, when) in [("usage", "day"), ("usage_hourly", "day, hour")] {
            if !has(table) {
                continue;
            }
            let moved = if has("usage_detail") {
                let lumped = "FROM main.usage_detail WHERE app IN ('system', 'other') \
                              AND resolve(app, program, unit) <> app";
                format!(
                    "UNION ALL SELECT {when}, resolve(app, program, unit), rx_bytes, tx_bytes {lumped} \
                     UNION ALL SELECT {when}, app, -rx_bytes, -tx_bytes {lumped}"
                )
            } else {
                String::new()
            };
            conn.execute_batch(&format!(
                "CREATE TEMP VIEW {table} AS
                 SELECT {when}, app, SUM(rx_bytes) AS rx_bytes, SUM(tx_bytes) AS tx_bytes FROM (
                     SELECT {when}, resolve(app, '', '') AS app, rx_bytes, tx_bytes FROM main.{table} {moved}
                 ) GROUP BY {when}, app HAVING SUM(rx_bytes) > 0 OR SUM(tx_bytes) > 0;"
            ))?;
        }
        for table in ["usage_detail", "usage_local"] {
            if has(table) {
                conn.execute_batch(&format!(
                    "CREATE TEMP VIEW {table} AS
                     SELECT day, hour, resolve(app, program, unit) AS app, network, program, folder, unit,
                            rx_bytes, tx_bytes
                     FROM main.{table};"
                ))?;
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rows(rows: &[(&str, &str, i64)]) -> Vec<(String, String, i64)> {
        rows.iter().map(|&(a, p, b)| (a.into(), p.into(), b)).collect()
    }

    #[test]
    fn package_managers_are_updates_and_helpers_are_containers() {
        let r = Resolver::default();
        assert_eq!(r.key("flatpak", "", ""), "updates");
        assert_eq!(r.key("pasta.avx2", "", ""), "containers");
        assert_eq!(r.key("other", "/usr/bin/dnf5", "session-c3.scope"), "updates");
        assert_eq!(r.key("other", "/usr/lib/apt/methods/http", "container"), "containers");
        assert_eq!(r.key("system", "/usr/bin/avahi-daemon", "avahi-daemon.service"), "system");
    }

    #[test]
    fn one_program_file_is_one_app_but_a_runtime_is_not() {
        let got = Resolver::from_rows(
            &rows(&[
                ("warp-terminal", "/opt/warp/warp", 40),
                ("dev.warp.Warp", "/opt/warp/warp", 1),
                ("com.cloudflare.WarpTaskbar", "/usr/lib/warp/warp-taskbar", 1),
                ("node", "/usr/bin/node", 5),
                ("next-server", "/usr/bin/node", 5),
                ("chrome", "/home/x/playwright/chrome", 15),
                ("com.google.Chrome", "/opt/google/chrome/chrome", 100),
            ]),
            |key| key == "dev.warp.Warp",
        );
        assert_eq!(got.key("warp-terminal", "", ""), "dev.warp.Warp");
        assert_eq!(got.key("com.cloudflare.WarpTaskbar", "", ""), "com.cloudflare.WarpTaskbar");
        assert_eq!(got.key("next-server", "", ""), "next-server");
        assert_eq!(got.key("chrome", "", ""), "chrome");
    }
}
