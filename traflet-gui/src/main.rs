//! The window. "Days": each day and its apps. "Live": the speed right now.

mod chart;
mod data;
mod draw;
mod format;
mod live;
mod names;
mod rows;

use data::State;
use eframe::egui;
use names::Names;
use std::collections::HashMap;
use std::path::PathBuf;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

const DEFAULT_DB: &str = "/var/lib/traflet/usage.db";
const REFRESH: Duration = Duration::from_secs(5);
const ICON_SIZE: f32 = 20.0;
const LIVE_REFRESH: Duration = Duration::from_secs(1);
const DEFAULT_LIVE: &str = "/run/traflet/live.tsv";

#[derive(Clone, Copy, PartialEq)]
enum Tab {
    Days,
    Live,
}

struct App {
    db: PathBuf,
    names: Names,
    icons: HashMap<String, Option<String>>,
    state: State,
    wanted: Option<String>,
    loaded_at: Instant,
    live_path: PathBuf,
    feed: Option<live::Feed>,
    tab: Tab,
}

impl App {
    fn new(db: PathBuf, live_path: PathBuf) -> App {
        let state = data::load(&db, None, now());
        App {
            db,
            names: Names::load(&app_dirs()),
            icons: HashMap::new(),
            state,
            wanted: None,
            loaded_at: Instant::now(),
            live_path,
            feed: None,
            tab: Tab::Days,
        }
    }

    fn reload(&mut self) {
        self.state = data::load(&self.db, self.wanted.as_deref(), now());
        self.loaded_at = Instant::now();
    }

    /// `file://` URI for an icon name or path, looked up once.
    fn icon_uri(&mut self, icon: &str, dark: bool) -> Option<String> {
        let theme = if dark { "breeze-dark" } else { "breeze" };
        self.icons
            .entry(format!("{theme}/{icon}"))
            .or_insert_with(|| {
                let path = if icon.starts_with('/') {
                    Some(PathBuf::from(icon))
                } else {
                    freedesktop_icons::lookup(icon)
                        .with_size(32)
                        .with_theme(theme)
                        .find()
                };
                path.map(|p| format!("file://{}", p.display()))
            })
            .clone()
    }
}

impl App {
    /// An app's icon and name, with the space kept when there is no icon.
    fn name_cell(&mut self, ui: &mut egui::Ui, entry: &names::Entry) {
        let dark = ui.visuals().dark_mode;
        let uri = entry.icon.as_deref().and_then(|i| self.icon_uri(i, dark));
        ui.horizontal(|ui| {
            match uri {
                Some(uri) => {
                    ui.add(egui::Image::new(uri).fit_to_exact_size(egui::Vec2::splat(ICON_SIZE)));
                }
                None => ui.add_space(ICON_SIZE + ui.spacing().item_spacing.x),
            }
            ui.label(&entry.name);
        });
    }

    fn days_view(&mut self, ui: &mut egui::Ui, days: &[data::Day], apps: &[data::AppUsage], selected: Option<&str>) -> Option<String> {
        let today = chrono::Local::now().format("%Y-%m-%d").to_string();
        let mut picked = None;
        egui::Panel::left("days").default_size(190.0).show(ui, |ui| {
            egui::ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
                for day in days {
                    let label = format!("{}   {}", format::day_label(&day.day, &today), format::bytes(day.total));
                    if ui.selectable_label(selected == Some(day.day.as_str()), label).clicked() {
                        picked = Some(day.day.clone());
                    }
                }
            });
        });
        egui::CentralPanel::default().show(ui, |ui| {
            let Some(day) = selected else {
                ui.label("No usage recorded yet.");
                return;
            };
            if let Some(clicked) = draw::days(ui, &chart::last_days(days, &today, 14), day, &today) {
                picked = Some(clicked);
            }
            ui.add_space(8.0);
            ui.heading(format::day_label(day, &today));
            let rows = rows::by_name(apps, &self.names);
            let largest = rows.first().map_or(1, |r| (r.rx + r.tx).max(1));
            egui::ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
                egui::Grid::new("apps").num_columns(5).striped(true).spacing([20.0, 8.0]).show(ui, |ui| {
                    for title in ["App", "Down", "Up", "Total", "Share of largest"] {
                        ui.strong(title);
                    }
                    ui.end_row();
                    for row in rows {
                        self.name_cell(ui, &row.entry);
                        ui.label(format::bytes(row.rx));
                        ui.label(format::bytes(row.tx));
                        ui.label(format::bytes(row.rx + row.tx));
                        draw::share(ui, (row.rx + row.tx) as f32 / largest as f32);
                        ui.end_row();
                    }
                });
            });
        });
        picked
    }

    fn live_view(&mut self, ui: &mut egui::Ui) {
        let feed = self.feed.take();
        egui::CentralPanel::default().show(ui, |ui| {
            let Some(feed) = &feed else {
                ui.label("No live data. The collector is not running.");
                return;
            };
            let (down, up) = draw::series(ui.visuals().dark_mode);
            let now = feed.points.last();
            ui.horizontal(|ui| {
                for (color, name, value) in [(down, "Down", now.map_or(0.0, |p| p.down)), (up, "Up", now.map_or(0.0, |p| p.up))] {
                    draw::key(ui, color);
                    ui.label(name);
                    ui.heading(format!("{}/s", format::bytes(value as u64)));
                    ui.add_space(24.0);
                }
            });
            draw::speed(ui, feed, 220.0);
            ui.add_space(8.0);
            ui.strong("Using the network right now");
            egui::ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
                if feed.apps.is_empty() {
                    ui.label("Nothing at the moment.");
                }
                egui::Grid::new("now").num_columns(3).striped(true).spacing([20.0, 8.0]).show(ui, |ui| {
                    let speeds: Vec<_> = feed
                        .apps
                        .iter()
                        .map(|(app, down, up)| data::AppUsage { app: app.clone(), rx: *down as u64, tx: *up as u64 })
                        .collect();
                    for row in rows::by_name(&speeds, &self.names).into_iter().take(8) {
                        self.name_cell(ui, &row.entry);
                        ui.label(format!("down {}/s", format::bytes(row.rx)));
                        ui.label(format!("up {}/s", format::bytes(row.tx)));
                        ui.end_row();
                    }
                });
            });
        });
        self.feed = feed;
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        if self.loaded_at.elapsed() >= REFRESH {
            self.reload();
        }
        if self.tab == Tab::Live {
            let text = std::fs::read_to_string(&self.live_path).unwrap_or_default();
            self.feed = live::parse(&text, now_ms());
        }
        ui.ctx().request_repaint_after(if self.tab == Tab::Live { LIVE_REFRESH } else { REFRESH });

        egui::Panel::top("tabs").show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.selectable_value(&mut self.tab, Tab::Days, "Days");
                ui.selectable_value(&mut self.tab, Tab::Live, "Live");
                if matches!(self.state, State::Ready { stale: true, .. }) {
                    ui.colored_label(ui.visuals().warn_fg_color, "Collector is not running. New usage is not being recorded.");
                }
            });
        });

        if self.tab == Tab::Live {
            self.live_view(ui);
            return;
        }
        // Taken out so that drawing can borrow self mutably for icons.
        let state = std::mem::replace(&mut self.state, State::NeverRan);
        let mut picked = None;
        match &state {
            State::NeverRan => message(ui, "Collector has not run yet."),
            State::Failed(error) => message(ui, &format!("Could not read the usage data: {error}")),
            State::Ready { days, apps, selected, .. } => picked = self.days_view(ui, days, apps, selected.as_deref()),
        }
        self.state = state;
        if picked.is_some() {
            self.wanted = picked;
            self.reload();
            ui.ctx().request_repaint();
        }
    }
}

fn message(ui: &mut egui::Ui, text: &str) {
    egui::CentralPanel::default().show(ui, |ui| {
        ui.centered_and_justified(|ui| ui.label(text));
    });
}

fn now_ms() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_millis() as u64)
}

fn now() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs())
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

fn main() -> eframe::Result {
    // TRAFLET_DB points the window at another database, for trying it out.
    // With another database, the live feed is the file beside it.
    let given = std::env::var_os("TRAFLET_DB").map(PathBuf::from);
    let live = given.as_ref().map_or_else(|| DEFAULT_LIVE.into(), |db| db.with_file_name("live.tsv"));
    let db = given.unwrap_or_else(|| DEFAULT_DB.into());
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_app_id("traflet")
            .with_inner_size([860.0, 600.0]),
        ..Default::default()
    };
    eframe::run_native(
        "Traflet",
        options,
        Box::new(move |cc| {
            egui_extras::install_image_loaders(&cc.egui_ctx);
            Ok(Box::new(App::new(db, live)))
        }),
    )
}
