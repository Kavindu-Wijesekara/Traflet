//! Everything Traflet's readers share: the usage database, the live feed, app
//! names and settings. Days are local `YYYY-MM-DD`, ranges include both ends,
//! sizes are bytes and speeds are bytes per second.

mod csv;
mod dates;
mod db;
mod live;
mod names;
mod network;
mod settings;

use names::{Entry, Names};
use serde::Serialize;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

pub use network::NOT_RECORDED;
pub use settings::Settings;

const DEFAULT_DB: &str = "/var/lib/traflet/usage.db";
const DEFAULT_LIVE: &str = "/run/traflet/live.tsv";
/// How many apps the status lists.
const TOP: usize = 5;
/// How many places an app's details list.
const PLACES: usize = 20;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Paths {
    pub db: PathBuf,
    pub live: PathBuf,
    pub settings: PathBuf,
}

impl Paths {
    /// `TRAFLET_DB` points at another database, with the live feed beside it,
    /// and `TRAFLET_SETTINGS` at another settings file.
    pub fn from_env() -> Paths {
        let given = std::env::var_os("TRAFLET_DB").map(PathBuf::from);
        let live = given.as_ref().map_or_else(|| DEFAULT_LIVE.into(), |db| db.with_file_name("live.tsv"));
        let settings = std::env::var_os("TRAFLET_SETTINGS").map(PathBuf::from).unwrap_or_else(|| {
            PathBuf::from(std::env::var_os("HOME").unwrap_or_default()).join(".config/traflet/settings.json")
        });
        Paths { db: given.unwrap_or_else(|| DEFAULT_DB.into()), live, settings }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum CollectorState {
    Ok,
    Stopped,
    NeverRan,
    Error,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Report {
    pub collector: CollectorState,
    pub error: Option<String>,
    pub from: String,
    pub to: String,
    pub rx: u64,
    pub tx: u64,
    /// Every day in the range, oldest first.
    pub days: Vec<DayTotal>,
    /// 24 entries for a single day that has hourly data, otherwise none.
    pub hours: Vec<HourTotal>,
    /// Largest first.
    pub apps: Vec<AppTotal>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct DayTotal {
    pub day: String,
    pub rx: u64,
    pub tx: u64,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct HourTotal {
    pub hour: u8,
    pub rx: u64,
    pub tx: u64,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct AppTotal {
    pub name: String,
    pub icon: Option<String>,
    pub rx: u64,
    pub tx: u64,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct History {
    pub name: String,
    pub days: Vec<DayTotal>,
    pub hours: Vec<HourTotal>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct NetworkTotal {
    pub label: String,
    pub rx: u64,
    pub tx: u64,
}

/// A program in a folder, or a service. Parts that could not be read are empty.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Place {
    pub program: String,
    pub folder: String,
    pub unit: String,
    pub rx: u64,
    pub tx: u64,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Details {
    /// Largest first, "Not recorded" last.
    pub networks: Vec<NetworkTotal>,
    /// The range added up by hour of the day: 24 entries, or none.
    pub hours: Vec<HourTotal>,
    /// Largest first.
    pub places: Vec<Place>,
    /// Over everything recorded, not only the range.
    pub first_day: Option<String>,
    pub last_day: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Live {
    /// Oldest first.
    pub points: Vec<Point>,
    /// Fastest first.
    pub apps: Vec<AppSpeed>,
}

/// One reading.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct Point {
    pub age_ms: u64,
    pub down: f64,
    pub up: f64,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct AppSpeed {
    pub name: String,
    pub icon: Option<String>,
    pub down: f64,
    pub up: f64,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Plan {
    pub limit_bytes: Option<u64>,
    pub used: u64,
    pub period_start: String,
    pub period_end: String,
    /// Where the period ends up at the rate so far.
    pub projected: u64,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Status {
    pub collector: CollectorState,
    pub down: f64,
    pub up: f64,
    pub points: Vec<Point>,
    pub now: Vec<AppSpeed>,
    pub today_rx: u64,
    pub today_tx: u64,
    pub today: Vec<AppTotal>,
    pub plan: Option<Plan>,
}

pub struct Core {
    paths: Paths,
    names: Names,
}

impl Core {
    pub fn new(paths: Paths) -> Core {
        Core::with_app_dirs(paths, &app_dirs())
    }

    /// Takes app names from these `applications` folders instead of the
    /// desktop's. Earlier folders win.
    pub fn with_app_dirs(paths: Paths, dirs: &[PathBuf]) -> Core {
        Core { paths, names: Names::load(dirs) }
    }

    pub fn report(&self, from: &str, to: &str, now_secs: u64) -> Report {
        self.report_on(from, to, None, now_secs)
    }

    /// The report for the networks under one label, or for all of them.
    pub fn report_on(&self, from: &str, to: &str, network: Option<&str>, now_secs: u64) -> Report {
        let mut report = Report {
            collector: CollectorState::NeverRan,
            error: None,
            from: from.into(),
            to: to.into(),
            rx: 0,
            tx: 0,
            days: Vec::new(),
            hours: Vec::new(),
            apps: Vec::new(),
        };
        let range = match dates::range(from, to) {
            Ok(range) => range,
            Err(error) => {
                report.collector = CollectorState::Error;
                report.error = Some(error);
                return report;
            }
        };
        report.from = range[0].clone();
        report.to = range[range.len() - 1].clone();
        report.days = day_totals(&range, &[]);
        if let Err(error) = self.read_report(&mut report, &range, network, now_secs) {
            report.collector = CollectorState::Error;
            report.error = Some(error.to_string());
        }
        report
    }

    fn read_report(
        &self,
        report: &mut Report,
        range: &[String],
        network: Option<&str>,
        now_secs: u64,
    ) -> rusqlite::Result<()> {
        let Some(conn) = db::open(&self.paths.db)? else { return Ok(()) };
        // One transaction, so the totals agree with each other.
        let conn = conn.unchecked_transaction()?;
        let labels = self.settings().network_labels;
        let rows = network::days(&conn, &report.from, &report.to, network, &labels)?;
        let hours = match range {
            [day] => by_hour(network::hourly(&conn, day, day, network, &labels)?),
            _ => Vec::new(),
        };
        let stale = db::stale(&conn, now_secs)?;

        report.collector = if stale { CollectorState::Stopped } else { CollectorState::Ok };
        report.rx = rows.iter().map(|r| r.rx).sum();
        report.tx = rows.iter().map(|r| r.tx).sum();
        report.days = day_totals(range, &rows);
        report.hours = hour_totals(hours.iter());
        report.apps = self.app_totals(&rows);
        Ok(())
    }

    /// One app's days (and hours, for a single day), by its display name.
    pub fn app_history(&self, name: &str, from: &str, to: &str) -> Result<History, String> {
        self.app_history_on(name, from, to, None)
    }

    pub fn app_history_on(&self, name: &str, from: &str, to: &str, network: Option<&str>) -> Result<History, String> {
        let range = dates::range(from, to)?;
        let (mut rows, mut hours) = (Vec::new(), Vec::new());
        if let Some(conn) = db::open(&self.paths.db).map_err(text)? {
            let labels = self.settings().network_labels;
            rows = network::days(&conn, &range[0], &range[range.len() - 1], network, &labels).map_err(text)?;
            if let [day] = range.as_slice() {
                hours = by_hour(network::hourly(&conn, day, day, network, &labels).map_err(text)?);
            }
        }
        rows.retain(|r| self.names.lookup(&r.app).name == name);
        Ok(History {
            name: name.into(),
            days: day_totals(&range, &rows),
            hours: hour_totals(hours.iter().filter(|r| self.names.lookup(&r.app).name == name)),
        })
    }

    /// Usage in the range by network label.
    pub fn networks(&self, from: &str, to: &str) -> Result<Vec<NetworkTotal>, String> {
        let range = dates::range(from, to)?;
        match db::open(&self.paths.db).map_err(text)? {
            Some(conn) => self.network_totals(&conn, &range[0], &range[range.len() - 1], |_| true).map_err(text),
            None => Ok(Vec::new()),
        }
    }

    /// Every network ever recorded, by connection name.
    pub fn known_networks(&self) -> Result<Vec<String>, String> {
        match db::open(&self.paths.db).map_err(text)? {
            Some(conn) => db::networks(&conn).map_err(text),
            None => Ok(Vec::new()),
        }
    }

    /// Where and as what an app ran, to work out what an unclear name is.
    pub fn app_details(&self, name: &str, from: &str, to: &str, network: Option<&str>) -> Result<Details, String> {
        let range = dates::range(from, to)?;
        let (from, to) = (&range[0], &range[range.len() - 1]);
        let mut details =
            Details { networks: Vec::new(), hours: Vec::new(), places: Vec::new(), first_day: None, last_day: None };
        let Some(conn) = db::open(&self.paths.db).map_err(text)? else { return Ok(details) };
        let labels = self.settings().network_labels;
        let is_it = |key: &str| self.names.lookup(key).name == name;

        details.networks = self.network_totals(&conn, from, to, is_it).map_err(text)?;
        details.networks.retain(|n| network.is_none_or(|wanted| n.label == wanted));

        let hours = by_hour(network::hourly(&conn, from, to, network, &labels).map_err(text)?);
        details.hours = hour_totals(hours.iter().filter(|r| is_it(&r.app)));

        let mut places: BTreeMap<(String, String, String), (u64, u64)> = BTreeMap::new();
        for d in db::details(&conn, from, to).map_err(text)? {
            let on_it = network.is_none_or(|wanted| network::label(&labels, &d.network) == wanted);
            if on_it && is_it(&d.app) {
                let sum = places.entry((d.program, d.folder, d.unit)).or_default();
                sum.0 += d.rx;
                sum.1 += d.tx;
            }
        }
        details.places = places
            .into_iter()
            .map(|((program, folder, unit), (rx, tx))| Place { program, folder, unit, rx, tx })
            .collect();
        details.places.sort_by_key(|p| std::cmp::Reverse(p.rx + p.tx));
        details.places.truncate(PLACES);

        for (app, first, last) in db::app_days(&conn).map_err(text)? {
            if is_it(&app) {
                if details.first_day.as_ref().is_none_or(|d| first < *d) {
                    details.first_day = Some(first);
                }
                if details.last_day.as_ref().is_none_or(|d| last > *d) {
                    details.last_day = Some(last);
                }
            }
        }
        Ok(details)
    }

    fn network_totals(
        &self,
        conn: &rusqlite::Connection,
        from: &str,
        to: &str,
        wanted: impl Fn(&str) -> bool,
    ) -> rusqlite::Result<Vec<NetworkTotal>> {
        let labels = self.settings().network_labels;
        let mut sums: BTreeMap<String, (u64, u64)> = BTreeMap::new();
        for d in db::details(conn, from, to)? {
            if wanted(&d.app) {
                let sum = sums.entry(network::label(&labels, &d.network)).or_default();
                sum.0 += d.rx;
                sum.1 += d.tx;
            }
        }
        let mut totals: Vec<_> = sums.into_iter().map(|(label, (rx, tx))| NetworkTotal { label, rx, tx }).collect();
        totals.sort_by_key(|n| std::cmp::Reverse(n.rx + n.tx));
        let rest = network::days(conn, from, to, Some(NOT_RECORDED), &labels)?;
        let (rx, tx) = rest.iter().filter(|r| wanted(&r.app)).fold((0, 0), |a, r| (a.0 + r.rx, a.1 + r.tx));
        if rx + tx > 0 {
            totals.push(NetworkTotal { label: NOT_RECORDED.into(), rx, tx });
        }
        Ok(totals)
    }

    /// `None` when the collector has not written a reading lately.
    pub fn live(&self, now_ms: u64) -> Option<Live> {
        let feed = live::parse(&std::fs::read_to_string(&self.paths.live).ok()?, now_ms)?;
        let mut apps: Vec<AppSpeed> = Vec::new();
        // Fastest first, so the icon kept is the busiest key's.
        for (key, down, up) in feed.apps {
            let Entry { name, icon } = self.names.lookup(&key);
            match apps.iter_mut().find(|a| a.name == name) {
                Some(app) => {
                    app.down += down;
                    app.up += up;
                }
                None => apps.push(AppSpeed { name, icon, down, up }),
            }
        }
        apps.sort_by(|a, b| (b.down + b.up).total_cmp(&(a.down + a.up)));
        Some(Live { points: feed.points, apps })
    }

    pub fn settings(&self) -> Settings {
        settings::load(&self.paths.settings)
    }

    pub fn save_settings(&self, s: &Settings) -> Result<(), String> {
        settings::save(&self.paths.settings, s)
    }

    /// Usage in the billing period holding `today`.
    pub fn plan(&self, today: &str) -> Result<Plan, String> {
        let settings = self.settings();
        let today = dates::day(today)?;
        let (start, end) = dates::period(today, settings.reset_day)?;
        let mut used = 0;
        // Days before recording began must not drag the daily average down.
        let mut counted_from = start;
        if let Some(conn) = db::open(&self.paths.db).map_err(text)? {
            let rows = db::days(&conn, &dates::text(start), &dates::text(today)).map_err(text)?;
            used = rows.iter().map(|r| r.rx + r.tx).sum();
            if let Some(first) = db::first_day(&conn).map_err(text)? {
                counted_from = dates::day(&first)?.clamp(start, today);
            }
        }
        let recorded = (today - counted_from).num_days() + 1;
        let remaining = (end - today).num_days();
        Ok(Plan {
            limit_bytes: settings.limit_bytes,
            used,
            period_start: dates::text(start),
            period_end: dates::text(end),
            projected: used + (u128::from(used) * remaining as u128 / recorded as u128) as u64,
        })
    }

    /// One line per day and app.
    pub fn export_csv(&self, from: &str, to: &str) -> Result<String, String> {
        self.export_csv_on(from, to, None)
    }

    pub fn export_csv_on(&self, from: &str, to: &str, network: Option<&str>) -> Result<String, String> {
        let range = dates::range(from, to)?;
        let mut lines: BTreeMap<(String, String), (u64, u64)> = BTreeMap::new();
        if let Some(conn) = db::open(&self.paths.db).map_err(text)? {
            let labels = self.settings().network_labels;
            for row in network::days(&conn, &range[0], &range[range.len() - 1], network, &labels).map_err(text)? {
                let sum = lines.entry((row.when, self.names.lookup(&row.app).name)).or_default();
                sum.0 += row.rx;
                sum.1 += row.tx;
            }
        }
        let mut out = String::from("day,app,download_bytes,upload_bytes\n");
        for ((day, app), (rx, tx)) in lines {
            out += &format!("{},{},{rx},{tx}\n", csv::cell(&day), csv::cell(&app));
        }
        Ok(out)
    }

    /// The file for an icon name, or for a path to an image.
    pub fn icon_path(&self, icon: &str, dark: bool) -> Option<PathBuf> {
        let path = Path::new(icon);
        if path.is_absolute() {
            let image = path
                .extension()
                .and_then(|e| e.to_str())
                .is_some_and(|e| ["png", "svg", "svgz", "xpm"].iter().any(|known| e.eq_ignore_ascii_case(known)));
            return (image && path.is_file()).then(|| path.into());
        }
        let theme = if dark { "breeze-dark" } else { "breeze" };
        freedesktop_icons::lookup(icon).with_size(32).with_theme(theme).find()
    }

    /// What a panel widget shows at a glance.
    pub fn status(&self, today: &str, now_ms: u64) -> Status {
        let report = self.report(today, today, now_ms / 1000);
        let Live { points, mut apps } = self.live(now_ms).unwrap_or(Live { points: Vec::new(), apps: Vec::new() });
        apps.truncate(TOP);
        let (down, up) = points.last().map_or((0.0, 0.0), |p| (p.down, p.up));
        let plan = match report.collector {
            CollectorState::Error => None,
            _ => self.settings().limit_bytes.and_then(|_| self.plan(today).ok()),
        };
        let mut top = report.apps;
        top.truncate(TOP);
        Status {
            collector: report.collector,
            down,
            up,
            points,
            now: apps,
            today_rx: report.rx,
            today_tx: report.tx,
            today: top,
            plan,
        }
    }

    /// Keys showing the same name added together, largest first.
    fn app_totals(&self, rows: &[db::Usage<String>]) -> Vec<AppTotal> {
        let mut keys: BTreeMap<&str, (u64, u64)> = BTreeMap::new();
        for row in rows {
            let sum = keys.entry(&row.app).or_default();
            sum.0 += row.rx;
            sum.1 += row.tx;
        }
        let mut keys: Vec<_> = keys.into_iter().collect();
        // Largest first, so the icon kept is the biggest key's.
        keys.sort_by_key(|(_, (rx, tx))| std::cmp::Reverse(rx + tx));
        let mut apps: Vec<AppTotal> = Vec::new();
        for (key, (rx, tx)) in keys {
            let Entry { name, icon } = self.names.lookup(key);
            match apps.iter_mut().find(|a| a.name == name) {
                Some(app) => {
                    app.rx += rx;
                    app.tx += tx;
                }
                None => apps.push(AppTotal { name, icon, rx, tx }),
            }
        }
        apps.sort_by(|a, b| (b.rx + b.tx).cmp(&(a.rx + a.tx)).then_with(|| a.name.cmp(&b.name)));
        apps
    }
}

/// Zero-filled totals for each day of `range`, which is sorted.
fn day_totals(range: &[String], rows: &[db::Usage<String>]) -> Vec<DayTotal> {
    let mut days: Vec<_> = range.iter().map(|day| DayTotal { day: day.clone(), rx: 0, tx: 0 }).collect();
    for row in rows {
        if let Ok(at) = range.binary_search(&row.when) {
            days[at].rx += row.rx;
            days[at].tx += row.tx;
        }
    }
    days
}

/// Rows keyed by hour of the day, whichever day they were on.
fn by_hour(rows: Vec<db::Usage<(String, u8)>>) -> Vec<db::Usage<u8>> {
    rows.into_iter().map(|r| db::Usage { when: r.when.1, app: r.app, rx: r.rx, tx: r.tx }).collect()
}

/// 24 zero-filled hours, or nothing when there are no rows at all.
fn hour_totals<'a>(rows: impl Iterator<Item = &'a db::Usage<u8>>) -> Vec<HourTotal> {
    let mut rows = rows.peekable();
    if rows.peek().is_none() {
        return Vec::new();
    }
    let mut hours: Vec<_> = (0..24).map(|hour| HourTotal { hour, rx: 0, tx: 0 }).collect();
    for row in rows {
        if let Some(total) = hours.get_mut(usize::from(row.when)) {
            total.rx += row.rx;
            total.tx += row.tx;
        }
    }
    hours
}

fn text(error: rusqlite::Error) -> String {
    error.to_string()
}

/// The XDG application directories, the user's own first.
fn app_dirs() -> Vec<PathBuf> {
    let data_home = std::env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".local/share")));
    let shared = std::env::var("XDG_DATA_DIRS").unwrap_or_else(|_| "/usr/local/share:/usr/share".into());
    data_home
        .into_iter()
        .chain(shared.split(':').filter(|d| !d.is_empty()).map(PathBuf::from))
        .map(|d| d.join("applications"))
        .collect()
}
