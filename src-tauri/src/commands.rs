use crate::state::{system_is_chinese, AppState, Preview};
use crate::{tray, window};
use jink_core::{catalog, matcher::Matcher, router, store, AppRef, Condition, Config};
use jink_platform::{data_url, native, DefaultStatus, InstalledBrowser, RequestOutcome};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use tauri::{AppHandle, State};
use tauri_plugin_autostart::ManagerExt;
use tauri_plugin_dialog::DialogExt;

/// Also in README.md and README_cn.md.
const SPONSORS_URL: &str = "https://github.com/sponsors/dbarobin";
const KOFI_URL: &str = "https://ko-fi.com/robinwen";

#[derive(Clone, Copy, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum DonationSite {
    GitHub,
    Kofi,
}

type Shared<'a> = State<'a, Arc<AppState>>;

#[derive(Serialize)]
pub struct BrowserInfo {
    #[serde(flatten)]
    browser: InstalledBrowser,
    icon: Option<String>,
}

#[derive(Serialize)]
pub struct Snapshot {
    config: Config,
    browsers: Vec<BrowserInfo>,
    default_status: DefaultStatus,
    autostart: bool,
    system_chinese: bool,
    platform: &'static str,
    version: String,
    was_reset: bool,
}

/// Everything the window needs to render. Rescans the installed browsers.
#[tauri::command(async)]
pub fn get_snapshot(app: AppHandle, state: Shared) -> Snapshot {
    state.rescan();
    let inner = state.read();
    let browsers = inner
        .browsers
        .iter()
        .map(|b| BrowserInfo { icon: native().icon(b).map(|i| data_url(&i)), browser: b.clone() })
        .collect();
    Snapshot {
        config: inner.config.clone(),
        browsers,
        default_status: native().default_status(),
        autostart: app.autolaunch().is_enabled().unwrap_or(false),
        system_chinese: system_is_chinese(),
        platform: std::env::consts::OS,
        version: app.package_info().version.to_string(),
        was_reset: state.reset,
    }
}

fn apply(app: &AppHandle, state: &AppState, config: Config) -> Result<(), String> {
    router::validate(&config).map_err(|(_, _, e)| e.to_string())?;
    state.save(config)?;
    window::apply_theme(app);
    tray::refresh(app).map_err(|e| e.to_string())
}

#[tauri::command(async)]
pub fn save_config(app: AppHandle, state: Shared, config: Config) -> Result<(), String> {
    apply(&app, &state, config)
}

/// `None` when the text cannot be read as a link.
#[tauri::command(async)]
pub fn explain(state: Shared, url: String, source: Option<AppRef>) -> Option<Preview> {
    let text = url.trim();
    let url =
        jink_platform::parse_link(text).or_else(|| jink_platform::parse_link(&format!("https://{text}")))?;
    Some(state.preview(url, source))
}

/// The reason a condition is invalid, if it is.
#[tauri::command]
pub fn check_condition(condition: Condition) -> Option<String> {
    Matcher::compile(&condition).err().map(|e| e.to_string())
}

#[derive(Serialize)]
pub struct SourceApps {
    known: Vec<AppRef>,
    running: Vec<AppRef>,
}

#[tauri::command(async)]
pub fn source_apps() -> SourceApps {
    let known = catalog::apps();
    let mut running = native().list_running_apps();
    running.retain(|app| !known.iter().any(|k| k.same_app(app)));
    running.sort_by_key(|a| a.name.to_lowercase());
    SourceApps { known, running }
}

/// Goes through the rules like any other link: the system would hand it back to Jink.
#[tauri::command]
pub fn open_donation(state: Shared, site: DonationSite) -> Result<(), String> {
    let address = match site {
        DonationSite::GitHub => SPONSORS_URL,
        DonationSite::Kofi => KOFI_URL,
    };
    let url = jink_platform::parse_link(address).ok_or("invalid link")?;
    state.try_open_link(&url, None)
}

#[tauri::command(async)]
pub fn default_status() -> DefaultStatus {
    native().default_status()
}

#[tauri::command(async)]
pub fn request_default() -> Result<RequestOutcome, String> {
    native().request_default().map_err(|e| e.to_string())
}

/// Returns the state the system reports afterwards.
#[tauri::command(async)]
pub fn set_autostart(app: AppHandle, enabled: bool) -> Result<bool, String> {
    let launcher = app.autolaunch();
    let result = if enabled { launcher.enable() } else { launcher.disable() };
    result.and_then(|()| launcher.is_enabled()).map_err(|e| e.to_string())
}

/// `false` when the user cancelled.
#[tauri::command(async)]
pub fn export_config(app: AppHandle, state: Shared) -> Result<bool, String> {
    let config = state.read().config.clone();
    let picked = app
        .dialog()
        .file()
        .add_filter("JSON", &["json"])
        .set_file_name("jink-backup.json")
        .blocking_save_file();
    let Some(path) = picked else { return Ok(false) };
    let path = path.into_path().map_err(|e| e.to_string())?;
    let json = serde_json::to_vec_pretty(&config).map_err(|e| e.to_string())?;
    std::fs::write(path, json).map_err(|e| e.to_string())?;
    Ok(true)
}

/// `None` when the user cancelled.
#[tauri::command(async)]
pub fn import_config(app: AppHandle, state: Shared) -> Result<Option<Config>, String> {
    let picked = app.dialog().file().add_filter("JSON", &["json"]).blocking_pick_file();
    let Some(path) = picked else { return Ok(None) };
    let path = path.into_path().map_err(|e| e.to_string())?;
    let config = store::read(&path).map_err(|e| e.to_string())?;
    apply(&app, &state, config.clone())?;
    Ok(Some(config))
}
