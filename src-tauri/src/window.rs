use crate::state::AppState;
use jink_core::Theme;
use std::sync::Arc;
use tauri::{AppHandle, Manager, WebviewUrl, WebviewWindowBuilder};

const LABEL: &str = "main";

fn theme(app: &AppHandle) -> Option<tauri::Theme> {
    match app.state::<Arc<AppState>>().read().config.preferences.theme {
        Theme::System => None,
        Theme::Light => Some(tauri::Theme::Light),
        Theme::Dark => Some(tauri::Theme::Dark),
    }
}

/// Shows the window, creating it if needed: closing destroys it to free the WebView.
pub fn open(app: &AppHandle) {
    if let Some(window) = app.get_webview_window(LABEL) {
        let _ = window.unminimize();
        let _ = window.show();
        let _ = window.set_focus();
        return;
    }
    let builder = WebviewWindowBuilder::new(app, LABEL, WebviewUrl::default())
        .title("Jink")
        .inner_size(920.0, 640.0)
        .min_inner_size(720.0, 480.0)
        .theme(theme(app))
        .center();
    #[cfg(target_os = "macos")]
    let builder = builder.title_bar_style(tauri::TitleBarStyle::Overlay).hidden_title(true);
    match builder.build() {
        Ok(window) => {
            // A Dock icon and the app menu, but only while the window exists.
            #[cfg(target_os = "macos")]
            {
                let _ = app.set_activation_policy(tauri::ActivationPolicy::Regular);
                let app = app.clone();
                window.on_window_event(move |event| {
                    if matches!(event, tauri::WindowEvent::Destroyed) {
                        let _ = app.set_activation_policy(tauri::ActivationPolicy::Accessory);
                    }
                });
            }
            let _ = window.set_focus();
        }
        Err(e) => eprintln!("jink: {e}"),
    }
}

pub fn apply_theme(app: &AppHandle) {
    if let Some(window) = app.get_webview_window(LABEL) {
        let _ = window.set_theme(theme(app));
    }
}
