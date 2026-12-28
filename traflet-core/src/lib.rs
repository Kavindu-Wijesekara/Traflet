//! Everything Traflet's readers share: the usage database, the live feed, app
//! names and settings. Days are local `YYYY-MM-DD`, ranges include both ends,
//! sizes are bytes and speeds are bytes per second.

mod csv;
mod dates;
mod db;
mod live;
mod names;
mod resolve;
mod network;
mod settings;

use names::{Entry, Names};
use serde::Serialize;
use crate::resolve::Resolver;
use rusqlite::Connection;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};
use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};

pub use network::{Filter, NOT_RECORDED, Traffic};
pub use settings::Settings;

const DEFAULT_DB: &str = "/var/lib/traflet/usage.db";
const DEFAULT_LIVE: &str = "/run/traflet/live.tsv";
/// How many apps the status lists.
const TOP: usize = 5;
/// How many places an app's details list.
const PLACES: usize = 20;
/// An app first seen within this many days is marked as new.
const NEW_DAYS: i64 = 7;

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
    /// First seen recently and not yet marked as known.
    pub fresh: bool,
    pub hidden: bool,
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
    /// Names merged into this one by renaming.
    pub renamed_from: Vec<String>,
    pub fresh: bool,
    pub hidden: bool,
}

/// One reading of the live feed.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Tick {
    pub at_ms: u64,
    pub dur_ms: u64,
    /// Everything in the reading, hidden apps included.
    pub rx: u64,
    pub tx: u64,
    pub apps: Vec<TickApp>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct TickApp {
    pub name: String,
    pub icon: Option<String>,
    pub rx: u64,
    pub tx: u64,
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
    /// The network label the limit is for. `None` counts every network.
    pub network: Option<String>,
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
    /// Worked out again from the database once it is old.
    resolver: Mutex<Option<(Instant, Arc<Resolver>)>>,
}

const RESOLVE_EVERY: Duration = Duration::from_secs(60);

impl Core {
    pub fn new(paths: Paths) -> Core {
        Core::with_app_dirs(paths, &app_dirs())
    }

    /// Takes app names from these `applications` folders instead of the
    /// desktop's. Earlier folders win.
    pub fn with_app_dirs(paths: Paths, dirs: &[PathBuf]) -> Core {
        Core { paths, names: Names::load(dirs), resolver: Mutex::new(None) }
    }

    /// The database, read through the resolver. `None` when there is none yet.
    fn connect(&self) -> rusqlite::Result<Option<Connection>> {
        let Some(conn) = db::open(&self.paths.db)? else { return Ok(None) };
        self.resolver(Some(&conn))?.apply(&conn)?;
        Ok(Some(conn))
    }

    /// The last one learnt, or a new one from `conn` when that is old.
    fn resolver(&self, conn: Option<&Connection>) -> rusqlite::Result<Arc<Resolver>> {
        let mut cached = self.resolver.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some((at, resolver)) = cached.as_ref()
            && (at.elapsed() < RESOLVE_EVERY || conn.is_none())
        {
            return Ok(Arc::clone(resolver));
        }
        let Some(conn) = conn else { return Ok(Arc::default()) };
        let resolver = Arc::new(Resolver::learn(conn, |key| self.names.has(key))?);
        *cached = Some((Instant::now(), Arc::clone(&resolver)));
        Ok(resolver)
    }

    pub fn report(&self, from: &str, to: &str, now_secs: u64) -> Report {
        self.report_on(from, to, &Filter::default(), now_secs)
    }

    /// The report for part of the traffic.
    pub fn report_on(&self, from: &str, to: &str, filter: &Filter, now_secs: u64) -> Report {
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
        if let Err(error) = self.read_report(&mut report, &range, filter, now_secs) {
            report.collector = CollectorState::Error;
            report.error = Some(error.to_string());
        }
        report
    }

    fn read_report(
        &self,
        report: &mut Report,
        range: &[String],
        filter: &Filter,
        now_secs: u64,
    ) -> rusqlite::Result<()> {
        let Some(conn) = self.connect()? else { return Ok(()) };
        // One transaction, so the totals agree with each other.
        let conn = conn.unchecked_transaction()?;
        let settings = self.settings();
        let labels = &settings.network_labels;
        let rows = network::days(&conn, &report.from, &report.to, filter, labels)?;
        let hours = match range {
            [day] => by_hour(network::hourly(&conn, day, day, filter, labels)?),
            _ => Vec::new(),
        };
        let stale = db::stale(&conn, now_secs)?;

        report.collector = if stale { CollectorState::Stopped } else { CollectorState::Ok };
        report.rx = rows.iter().map(|r| r.rx).sum();
        report.tx = rows.iter().map(|r| r.tx).sum();
        report.days = day_totals(range, &rows);
        report.hours = hour_totals(hours.iter());
        report.apps = self.app_totals(&rows, &settings);
        self.mark_new(&conn, &mut report.apps, &settings, now_secs)?;
        Ok(())
    }

    /// One app's days (and hours, for a single day), by its display name.
    pub fn app_history(&self, name: &str, from: &str, to: &str) -> Result<History, String> {
        self.app_history_on(name, from, to, &Filter::default())
    }

    pub fn app_history_on(&self, name: &str, from: &str, to: &str, filter: &Filter) -> Result<History, String> {
        let range = dates::range(from, to)?;
        let settings = self.settings();
        let labels = &settings.network_labels;
        let (mut rows, mut hours) = (Vec::new(), Vec::new());
        if let Some(conn) = self.connect().map_err(text)? {
            rows = network::days(&conn, &range[0], &range[range.len() - 1], filter, labels).map_err(text)?;
            if let [day] = range.as_slice() {
                hours = by_hour(network::hourly(&conn, day, day, filter, labels).map_err(text)?);
            }
        }
        rows.retain(|r| self.named(&r.app, &settings).name == name);
        Ok(History {
            name: name.into(),
            days: day_totals(&range, &rows),
            hours: hour_totals(hours.iter().filter(|r| self.named(&r.app, &settings).name == name)),
        })
    }

    /// The apps that used data in one hour of one day.
    pub fn hour_apps(&self, day: &str, hour: u8, filter: &Filter) -> Result<Vec<AppTotal>, String> {
        dates::day(day)?;
        let Some(conn) = self.connect().map_err(text)? else { return Ok(Vec::new()) };
        let settings = self.settings();
        let mut rows = by_hour(network::hourly(&conn, day, day, filter, &settings.network_labels).map_err(text)?);
        rows.retain(|r| r.when == hour);
        let rows: Vec<_> =
            rows.into_iter().map(|r| db::Usage { when: day.to_string(), app: r.app, rx: r.rx, tx: r.tx }).collect();
        Ok(self.app_totals(&rows, &settings))
    }

    /// Usage in the range by network label.
    pub fn networks(&self, from: &str, to: &str) -> Result<Vec<NetworkTotal>, String> {
        let range = dates::range(from, to)?;
        match self.connect().map_err(text)? {
            Some(conn) => self
                .network_totals(&conn, &range[0], &range[range.len() - 1], &Filter::default(), |_| true)
                .map_err(text),
            None => Ok(Vec::new()),
        }
    }

    /// Every network ever recorded, by connection name.
    pub fn known_networks(&self) -> Result<Vec<String>, String> {
        match self.connect().map_err(text)? {
            Some(conn) => db::networks(&conn).map_err(text),
            None => Ok(Vec::new()),
        }
    }

    /// Where and as what an app ran, to work out what an unclear name is.
    pub fn app_details(&self, name: &str, from: &str, to: &str, filter: &Filter) -> Result<Details, String> {
        let range = dates::range(from, to)?;
        let (from, to) = (&range[0], &range[range.len() - 1]);
        let settings = self.settings();
        let labels = &settings.network_labels;
        let mut details = Details {
            networks: Vec::new(),
            hours: Vec::new(),
            places: Vec::new(),
            first_day: None,
            last_day: None,
            renamed_from: settings.aliases.iter().filter(|(_, new)| *new == name).map(|(old, _)| old.clone()).collect(),
            fresh: false,
            hidden: settings.hidden.contains(name),
        };
        let Some(conn) = self.connect().map_err(text)? else { return Ok(details) };
        let is_it = |key: &str| self.named(key, &settings).name == name;

        details.networks = self.network_totals(&conn, from, to, filter, is_it).map_err(text)?;

        let hours = by_hour(network::hourly(&conn, from, to, filter, labels).map_err(text)?);
        details.hours = hour_totals(hours.iter().filter(|r| is_it(&r.app)));

        let mut places: BTreeMap<(String, String, String), (u64, u64)> = BTreeMap::new();
        for d in network::details(&conn, from, to, filter, labels).map_err(text)? {
            if is_it(&d.app) {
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

    /// Gives an app another name. A name already in use merges the two, and a
    /// blank one undoes the renaming.
    pub fn rename(&self, name: &str, to: &str) -> Result<(), String> {
        let mut settings = self.settings();
        let to = to.trim();
        if to.is_empty() {
            settings.aliases.retain(|_, new| new != name);
        } else {
            let mut merged = false;
            for new in settings.aliases.values_mut().filter(|new| *new == name) {
                *new = to.to_string();
                merged = true;
            }
            // An app recorded under this name has to move too.
            let recorded = match self.connect().map_err(text)? {
                Some(conn) => {
                    db::app_days(&conn).map_err(text)?.iter().any(|(key, ..)| self.names.lookup(key).name == name)
                }
                None => false,
            };
            if recorded || !merged {
                settings.aliases.insert(name.to_string(), to.to_string());
            }
        }
        self.save_settings(&settings)
    }

    pub fn set_known(&self, name: &str, known: bool) -> Result<(), String> {
        let mut settings = self.settings();
        if known {
            settings.known.insert(name.into());
        } else {
            settings.known.remove(name);
        }
        self.save_settings(&settings)
    }

    pub fn set_hidden(&self, name: &str, hidden: bool) -> Result<(), String> {
        let mut settings = self.settings();
        if hidden {
            settings.hidden.insert(name.into());
        } else {
            settings.hidden.remove(name);
        }
        self.save_settings(&settings)
    }

    /// Readings of the live feed taken after `since_ms`.
    pub fn ticks(&self, since_ms: u64) -> Vec<Tick> {
        let feed = std::fs::read_to_string(&self.paths.live).unwrap_or_default();
        let settings = self.settings();
        live::readings(&feed, since_ms)
            .into_iter()
            .map(|reading| {
                let mut apps: Vec<TickApp> = Vec::new();
                let (all_rx, all_tx) = reading.apps.iter().fold((0, 0), |a, (_, rx, tx)| (a.0 + rx, a.1 + tx));
                for (key, rx, tx) in reading.apps {
                    let Entry { name, icon } = self.named(&key, &settings);
                    if settings.hidden.contains(&name) {
                        continue;
                    }
                    match apps.iter_mut().find(|a| a.name == name) {
                        Some(app) => {
                            app.rx += rx;
                            app.tx += tx;
                        }
                        None => apps.push(TickApp { name, icon, rx, tx }),
                    }
                }
                Tick { at_ms: reading.at_ms, dur_ms: reading.dur_ms, rx: all_rx, tx: all_tx, apps }
            })
            .collect()
    }

    /// The name and icon of an app key, with the user's own name for it.
    fn named(&self, key: &str, settings: &Settings) -> Entry {
        // The live feed does not come from the database, so resolve it here.
        let resolver = self.resolver(None).unwrap_or_default();
        let mut entry = self.names.lookup(resolver.key(key, "", ""));
        if let Some(name) = settings.aliases.get(&entry.name) {
            entry.name = name.clone();
        }
        entry
    }

    fn mark_new(
        &self,
        conn: &rusqlite::Connection,
        apps: &mut [AppTotal],
        settings: &Settings,
        now_secs: u64,
    ) -> rusqlite::Result<()> {
        let Some(today) = chrono::DateTime::from_timestamp(now_secs as i64, 0) else { return Ok(()) };
        let today = today.with_timezone(&chrono::Local).date_naive();
        let mut first: HashMap<String, String> = HashMap::new();
        for (key, day, _) in db::app_days(conn)? {
            let seen = first.entry(self.named(&key, settings).name).or_insert_with(|| day.clone());
            if day < *seen {
                *seen = day;
            }
        }
        // Everything is "first seen" on the day recording began.
        let Some(start) = first.values().min().cloned() else { return Ok(()) };
        for app in apps {
            let Some(day) = first.get(&app.name) else { continue };
            let age = dates::day(day).map(|d| (today - d).num_days());
            app.fresh = *day > start && age.is_ok_and(|a| (0..NEW_DAYS).contains(&a)) && !settings.known.contains(&app.name);
        }
        Ok(())
    }

    fn network_totals(
        &self,
        conn: &rusqlite::Connection,
        from: &str,
        to: &str,
        filter: &Filter,
        wanted: impl Fn(&str) -> bool,
    ) -> rusqlite::Result<Vec<NetworkTotal>> {
        let labels = self.settings().network_labels;
        let mut sums: BTreeMap<String, (u64, u64)> = BTreeMap::new();
        for d in network::details(conn, from, to, filter, &labels)? {
            if wanted(&d.app) {
                let sum = sums.entry(network::label(&labels, &d.network)).or_default();
                sum.0 += d.rx;
                sum.1 += d.tx;
            }
        }
        let mut totals: Vec<_> = sums.into_iter().map(|(label, (rx, tx))| NetworkTotal { label, rx, tx }).collect();
        totals.sort_by_key(|n| std::cmp::Reverse(n.rx + n.tx));
        if filter.network.as_deref().is_none_or(|n| n == NOT_RECORDED) {
            let rest = Filter { network: Some(NOT_RECORDED.into()), traffic: filter.traffic };
            let rest = network::days(conn, from, to, &rest, &labels)?;
            let (rx, tx) = rest.iter().filter(|r| wanted(&r.app)).fold((0, 0), |a, r| (a.0 + r.rx, a.1 + r.tx));
            if rx + tx > 0 {
                totals.push(NetworkTotal { label: NOT_RECORDED.into(), rx, tx });
            }
        }
        Ok(totals)
    }

    /// `None` when the collector has not written a reading lately.
    pub fn live(&self, now_ms: u64) -> Option<Live> {
        let feed = live::parse(&std::fs::read_to_string(&self.paths.live).ok()?, now_ms)?;
        let settings = self.settings();
        let mut apps: Vec<AppSpeed> = Vec::new();
        // Fastest first, so the icon kept is the busiest key's.
        for (key, down, up) in feed.apps {
            let Entry { name, icon } = self.named(&key, &settings);
            if settings.hidden.contains(&name) {
                continue;
            }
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

    /// Usage on every network in the billing period holding `today`.
    pub fn plan(&self, today: &str) -> Result<Plan, String> {
        let settings = self.settings();
        self.plan_for(today, None, settings.limit_bytes, &settings)
    }

    /// One entry for each limit set. With none set, the usage on every network.
    pub fn plans(&self, today: &str) -> Result<Vec<Plan>, String> {
        let settings = self.settings();
        let mut plans = Vec::new();
        if settings.limit_bytes.is_some() || settings.limits.is_empty() {
            plans.push(self.plan_for(today, None, settings.limit_bytes, &settings)?);
        }
        for (network, &limit) in &settings.limits {
            plans.push(self.plan_for(today, Some(network), Some(limit), &settings)?);
        }
        Ok(plans)
    }

    fn plan_for(
        &self,
        today: &str,
        network: Option<&str>,
        limit_bytes: Option<u64>,
        settings: &Settings,
    ) -> Result<Plan, String> {
        let today = dates::day(today)?;
        let (start, end) = dates::period(today, settings.reset_day)?;
        let mut used = 0;
        // Days before recording began must not drag the daily average down.
        let mut counted_from = start;
        if let Some(conn) = self.connect().map_err(text)? {
            // Local traffic does not use the data plan.
            let internet = Filter { network: network.map(Into::into), traffic: Traffic::Internet };
            let rows = network::days(&conn, &dates::text(start), &dates::text(today), &internet, &settings.network_labels)
                .map_err(text)?;
            used = rows.iter().map(|r| r.rx + r.tx).sum();
            // A single network is only known from when networks were recorded.
            let first = match network {
                Some(_) => db::first_detail_day(&conn),
                None => db::first_day(&conn),
            };
            if let Some(first) = first.map_err(text)? {
                counted_from = dates::day(&first)?.clamp(start, today);
            }
        }
        let recorded = (today - counted_from).num_days() + 1;
        let remaining = (end - today).num_days();
        Ok(Plan {
            network: network.map(Into::into),
            limit_bytes,
            used,
            period_start: dates::text(start),
            period_end: dates::text(end),
            projected: used + (u128::from(used) * remaining as u128 / recorded as u128) as u64,
        })
    }

    /// One line per day and app.
    pub fn export_csv(&self, from: &str, to: &str) -> Result<String, String> {
        self.export_csv_on(from, to, &Filter::default())
    }

    pub fn export_csv_on(&self, from: &str, to: &str, filter: &Filter) -> Result<String, String> {
        let range = dates::range(from, to)?;
        let mut lines: BTreeMap<(String, String), (u64, u64)> = BTreeMap::new();
        if let Some(conn) = self.connect().map_err(text)? {
            let settings = self.settings();
            let labels = &settings.network_labels;
            for row in network::days(&conn, &range[0], &range[range.len() - 1], filter, labels).map_err(text)? {
                let sum = lines.entry((row.when, self.named(&row.app, &settings).name)).or_default();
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
            // Room for one: the limit closest to running out.
            _ => self.plans(today).unwrap_or_default().into_iter().filter(|p| p.limit_bytes.is_some()).max_by(
                |a, b| {
                    let share = |p: &Plan| p.used as f64 / p.limit_bytes.unwrap_or(1).max(1) as f64;
                    share(a).total_cmp(&share(b))
                },
            ),
        };
        let mut top = report.apps;
        top.retain(|a| !a.hidden);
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
    fn app_totals(&self, rows: &[db::Usage<String>], settings: &Settings) -> Vec<AppTotal> {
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
            let Entry { name, icon } = self.named(key, settings);
            match apps.iter_mut().find(|a| a.name == name) {
                Some(app) => {
                    app.rx += rx;
                    app.tx += tx;
                }
                None => {
                    let hidden = settings.hidden.contains(&name);
                    apps.push(AppTotal { name, icon, rx, tx, fresh: false, hidden });
                }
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
