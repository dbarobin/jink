//! Everything Jink needs from the operating system.

mod profiles;
pub mod resolve;

#[cfg(target_os = "macos")]
pub mod macos;
#[cfg(target_os = "macos")]
use macos as native_impl;

#[cfg(windows)]
pub mod windows;
#[cfg(windows)]
use windows as native_impl;

use jink_core::{AppRef, BrowserRef};
use serde::Serialize;
use std::path::PathBuf;
use thiserror::Error;
use url::Url;

pub const APP_ID: &str = "io.github.dbarobin.jink";

#[derive(Debug, Error)]
pub enum PlatformError {
    #[error("Jink must run from an installed app bundle to become the default browser")]
    NotBundled,
    #[error("the browser could not be opened: {0}")]
    Launch(String),
    #[error("system call failed: {0}")]
    System(String),
}

pub type Result<T> = std::result::Result<T, PlatformError>;

#[derive(Debug, Clone, Serialize)]
pub struct InstalledBrowser {
    pub browser: BrowserRef,
    pub name: String,
    /// The `.app` bundle on macOS, the executable on Windows.
    pub path: PathBuf,
    pub profiles: Vec<Profile>,
    /// The system denied access to the names, so `profiles` shows folder names.
    pub profile_names_hidden: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Profile {
    /// The value the browser expects on its command line.
    pub id: String,
    pub name: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum DefaultStatus {
    Default,
    NotDefault,
    /// Running unbundled (e.g. `tauri dev`), so it cannot be the default.
    Unavailable,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum RequestOutcome {
    /// The system is asking the user to confirm.
    Prompted,
    /// System settings were opened; the user has to choose Jink there.
    SettingsOpened,
}

pub trait Platform: Send + Sync {
    /// Installed browsers, never including Jink itself.
    fn list_browsers(&self) -> Vec<InstalledBrowser>;
    fn list_running_apps(&self) -> Vec<AppRef>;
    fn default_status(&self) -> DefaultStatus;
    /// The browser that currently handles https links, unless that is Jink.
    fn current_default(&self, browsers: &[InstalledBrowser]) -> Option<BrowserRef>;
    fn request_default(&self) -> Result<RequestOutcome>;
    fn open(&self, url: &Url, browser: &InstalledBrowser, profile: Option<&str>) -> Result<()>;
    /// The browser's icon as PNG bytes, where supported.
    fn icon(&self, _browser: &InstalledBrowser) -> Option<Vec<u8>> {
        None
    }
}

pub fn native() -> &'static dyn Platform {
    &native_impl::Native
}

/// Where the configuration lives. Shared by the GUI and the Windows link path.
pub fn config_dir() -> Option<PathBuf> {
    dirs::config_dir().map(|d| d.join(APP_ID))
}

pub fn data_url(png: &[u8]) -> String {
    use base64::Engine;
    let body = base64::engine::general_purpose::STANDARD.encode(png);
    format!("data:image/png;base64,{body}")
}

/// Turns a command line argument into a link: a web URL or a local HTML file.
pub fn parse_link(arg: &str) -> Option<Url> {
    if let Ok(url) = Url::parse(arg) {
        if matches!(url.scheme(), "http" | "https" | "file") {
            return Some(url);
        }
    }
    let path = std::path::Path::new(arg);
    let html = path
        .extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| ["html", "htm", "xhtml", "shtml"].contains(&e.to_ascii_lowercase().as_str()));
    if html && path.is_absolute() {
        return Url::from_file_path(path).ok();
    }
    None
}

#[cfg(test)]
mod tests {
    use super::parse_link;

    #[test]
    fn links_are_web_urls_or_html_files() {
        assert!(parse_link("https://a.com/?q=1&x=2").is_some());
        assert!(parse_link("HTTP://a.com").is_some());
        for other in ["--autostart", "javascript:alert(1)", "ms-settings:x", "notes.html", ""] {
            assert!(parse_link(other).is_none(), "{other}");
        }
        #[cfg(unix)]
        assert_eq!(parse_link("/tmp/a b.html").unwrap().as_str(), "file:///tmp/a%20b.html");
    }
}
