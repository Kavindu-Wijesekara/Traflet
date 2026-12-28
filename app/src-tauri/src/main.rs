//! The Traflet window. The page asks for data through the commands below;
//! all reading happens in `traflet-core`.

mod about;
mod files;
mod frames;

use traflet_core::{AppTotal, Core, Details, Filter, History, Live, NetworkTotal, Paths, Plan, Report, Settings, Tick};
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use tauri::{AppHandle, Manager, State};
use tauri_plugin_window_state::StateFlags;

// `(async)` keeps file and database reads off the window's own thread.

#[tauri::command(async)]
fn get_report(core: State<'_, Core>, from: String, to: String, filter: Filter) -> Report {
    core.report_on(&from, &to, &filter, since_epoch().as_secs())
}

#[tauri::command(async)]
fn get_app_history(core: State<'_, Core>, name: String, from: String, to: String, filter: Filter) -> Result<History, String> {
    core.app_history_on(&name, &from, &to, &filter)
}

#[tauri::command(async)]
fn get_app_details(core: State<'_, Core>, name: String, from: String, to: String, filter: Filter) -> Result<Details, String> {
    core.app_details(&name, &from, &to, &filter)
}

#[tauri::command(async)]
fn get_hour_apps(core: State<'_, Core>, day: String, hour: u8, filter: Filter) -> Result<Vec<AppTotal>, String> {
    core.hour_apps(&day, hour, &filter)
}

#[tauri::command(async)]
fn get_ticks(core: State<'_, Core>, since: u64) -> Vec<Tick> {
    core.ticks(since)
}

#[tauri::command(async)]
fn rename_app(core: State<'_, Core>, name: String, to: String) -> Result<(), String> {
    core.rename(&name, &to)
}

#[tauri::command(async)]
fn set_known(core: State<'_, Core>, name: String, known: bool) -> Result<(), String> {
    core.set_known(&name, known)
}

#[tauri::command(async)]
fn set_hidden(core: State<'_, Core>, name: String, hidden: bool) -> Result<(), String> {
    core.set_hidden(&name, hidden)
}

#[tauri::command(async)]
fn get_networks(core: State<'_, Core>, from: String, to: String) -> Result<Vec<NetworkTotal>, String> {
    core.networks(&from, &to)
}

#[tauri::command(async)]
fn get_known_networks(core: State<'_, Core>) -> Result<Vec<String>, String> {
    core.known_networks()
}

#[tauri::command(async)]
fn describe(program: String, unit: String) -> Option<String> {
    about::describe(&program, &unit)
}

#[tauri::command(async)]
fn get_live(core: State<'_, Core>) -> Option<Live> {
    core.live(since_epoch().as_millis() as u64)
}

#[tauri::command(async)]
fn get_settings(core: State<'_, Core>) -> Settings {
    core.settings()
}

#[tauri::command(async)]
fn save_settings(core: State<'_, Core>, settings: Settings) -> Result<(), String> {
    core.save_settings(&settings)
}

#[tauri::command(async)]
fn get_plans(core: State<'_, Core>) -> Result<Vec<Plan>, String> {
    core.plans(&chrono::Local::now().format("%Y-%m-%d").to_string())
}

#[tauri::command(async)]
fn export_csv(
    app: AppHandle,
    core: State<'_, Core>,
    from: String,
    to: String,
    filter: Filter,
) -> Result<String, String> {
    let paths = app.path();
    let dir = paths
        .download_dir()
        .or_else(|_| paths.home_dir().map(|h| h.join("Downloads")))
        .map_err(|e| e.to_string())?;
    let text = core.export_csv_on(&from, &to, &filter)?;
    Ok(files::save_csv(&dir, &from, &to, &text)?.display().to_string())
}

#[tauri::command(async)]
fn get_icon(core: State<'_, Core>, icon: String, dark: bool) -> Option<String> {
    files::data_url(&core.icon_path(&icon, dark)?)
}

fn since_epoch() -> Duration {
    SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default()
}

fn main() {
    // WebKit's DMA-BUF renderer costs about 60 MB more here. The compositing
    // switch is deliberately left alone: turning that off costs far more CPU.
    if std::env::var_os("WEBKIT_DISABLE_DMABUF_RENDERER").is_none() {
        // SAFETY: first thing in `main`, before GTK, WebKit or any thread exists.
        unsafe { std::env::set_var("WEBKIT_DISABLE_DMABUF_RENDERER", "1") };
    }
    tauri::Builder::default()
        // Opening Traflet again, for example from the panel widget, brings
        // the open window forward.
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            if let Some(window) = app.get_webview_window("main") {
                let _ = window.unminimize();
                let _ = window.set_focus();
            }
        }))
        // Where and how big the window was. Wayland decides positions itself,
        // so there only the size and the maximized state come back.
        .plugin(
            tauri_plugin_window_state::Builder::default()
                .with_state_flags(StateFlags::SIZE | StateFlags::POSITION | StateFlags::MAXIMIZED)
                .build(),
        )
        .manage(Core::new(Paths::from_env()))
        .manage(frames::Frames::default())
        .invoke_handler(tauri::generate_handler![
            get_report,
            get_app_history,
            get_app_details,
            get_networks,
            get_known_networks,
            describe,
            get_hour_apps,
            get_ticks,
            rename_app,
            set_known,
            set_hidden,
            get_live,
            get_settings,
            save_settings,
            get_plans,
            export_csv,
            get_icon,
            frames::window_shown
        ])
        .run(tauri::generate_context!())
        .expect("could not open the Traflet window");
}
