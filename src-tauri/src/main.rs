#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod commands;
mod state;
mod tray;
mod window;

use state::AppState;
use std::sync::Arc;
use tauri::RunEvent;
use tauri_plugin_autostart::MacosLauncher;

/// Passed by the login item, so that Jink starts without a window.
const AUTOSTART_ARG: &str = "--autostart";

fn main() {
    #[cfg(windows)]
    if handle_command_line() {
        return;
    }

    let state = Arc::new(AppState::load());

    #[cfg(target_os = "macos")]
    {
        let state = state.clone();
        jink_platform::macos::on_open_url(move |url, source| state.open_link(&url, source.as_ref()));
    }

    let builder = tauri::Builder::default();
    #[cfg(windows)]
    let builder = builder.plugin(tauri_plugin_single_instance::init(|app, _, _| window::open(app)));

    #[allow(unused_mut)]
    let mut app = builder
        .plugin(tauri_plugin_autostart::init(MacosLauncher::LaunchAgent, Some(vec![AUTOSTART_ARG])))
        .plugin(tauri_plugin_dialog::init())
        .manage(state.clone())
        .invoke_handler(tauri::generate_handler![
            commands::get_snapshot,
            commands::save_config,
            commands::explain,
            commands::check_condition,
            commands::source_apps,
            commands::default_status,
            commands::request_default,
            commands::set_autostart,
            commands::export_config,
            commands::import_config,
            commands::open_donation,
        ])
        .setup(|app| {
            tray::create(app.handle())?;
            // Keep the registration pointing at the current install location.
            #[cfg(all(windows, not(debug_assertions)))]
            let _ = jink_platform::windows::register();
            let state = app.state::<Arc<AppState>>();
            let quiet = std::env::args().any(|a| a == AUTOSTART_ARG) || state.launched_by_link();
            if !quiet {
                window::open(app.handle());
            }
            Ok(())
        })
        .build(tauri::generate_context!())
        .expect("failed to start Jink");

    #[cfg(target_os = "macos")]
    app.set_activation_policy(tauri::ActivationPolicy::Accessory);

    app.run(move |app, event| match event {
        // Closing the window destroys it; Jink stays in the tray.
        RunEvent::ExitRequested { code: None, api, .. } => api.prevent_exit(),
        #[cfg(target_os = "macos")]
        RunEvent::Reopen { .. } => window::open(app),
        // HTML files, and links if our own handler could not be installed.
        #[cfg(target_os = "macos")]
        RunEvent::Opened { urls } => urls.iter().for_each(|url| state.open_link(url, None)),
        _ => {
            let _ = app;
        }
    });
}

use tauri::Manager;

/// Links are routed right here, without starting the GUI or contacting the
/// running instance.
#[cfg(windows)]
fn handle_command_line() -> bool {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.iter().any(|a| a == "--unregister") {
        jink_platform::windows::unregister();
        return true;
    }
    let Some(url) = args.iter().find_map(|a| jink_platform::parse_link(a)) else {
        return false;
    };
    let source = jink_platform::windows::source_app();
    if let Err(e) = AppState::load_read_only().try_open_link(&url, source.as_ref()) {
        jink_platform::windows::alert(&e);
    }
    true
}
