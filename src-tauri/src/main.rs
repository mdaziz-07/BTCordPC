#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod settings;

use serde::{Deserialize, Serialize};
use settings::Settings;
use std::{path::PathBuf, sync::Mutex};
use tauri::{
    menu::{Menu, MenuItem},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
    webview::NewWindowResponse,
    AppHandle, Manager, State, WebviewWindow, WebviewWindowBuilder, WindowEvent,
};

struct Profile {
    path: PathBuf,
    settings: Mutex<Settings>,
}

#[tauri::command]
fn settings_v1(
    app: AppHandle,
    profile: State<'_, Profile>,
    change: Option<Settings>,
) -> Result<Settings, String> {
    let mut current = profile
        .settings
        .lock()
        .map_err(|_| "settings unavailable")?;
    if let Some(next) = change {
        let tray = app.tray_by_id("player").ok_or("tray unavailable")?;
        tray.set_visible(next.close_to_tray)
            .map_err(|e| e.to_string())?;
        if let Err(e) = next.save(&profile.path) {
            let _ = tray.set_visible(current.close_to_tray);
            return Err(e.to_string());
        }
        *current = next;
    }
    Ok(*current)
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
enum Action {
    State,
    Drag,
    Minimize,
    Maximize,
    Close,
    Fullscreen(bool),
}

#[derive(Serialize)]
struct WindowState {
    maximized: bool,
    fullscreen: bool,
}

#[tauri::command]
fn window_v1(window: WebviewWindow, action: Action) -> tauri::Result<WindowState> {
    match action {
        Action::State => {}
        Action::Drag => window.start_dragging()?,
        Action::Minimize => window.minimize()?,
        Action::Maximize if window.is_maximized()? => window.unmaximize()?,
        Action::Maximize => window.maximize()?,
        Action::Close => window.close()?,
        Action::Fullscreen(on) => window.set_fullscreen(on)?,
    }
    Ok(WindowState {
        maximized: window.is_maximized()?,
        fullscreen: window.is_fullscreen()?,
    })
}

#[tauri::command]
fn runtime_v1(app: AppHandle) -> String {
    app.package_info().version.to_string()
}

fn restore(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.show();
        let _ = window.unminimize();
        let _ = window.set_focus();
    }
}

fn local(url: &tauri::Url) -> bool {
    url.scheme() == "https"
        && url.host_str() == Some("tauri.localhost")
        && url.port().is_none()
        && url.username().is_empty()
        && url.password().is_none()
}

fn main() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![window_v1, settings_v1, runtime_v1])
        .setup(|app| {
            let path = app.path().app_config_dir()?.join("desktop.json");
            let settings = Settings::load(&path)?;
            app.manage(Profile {
                path,
                settings: Mutex::new(settings),
            });

            let open = MenuItem::with_id(app, "open", "Open BitChord", true, None::<&str>)?;
            let quit = MenuItem::with_id(app, "quit", "Quit BitChord", true, None::<&str>)?;
            let menu = Menu::with_items(app, &[&open, &quit])?;
            TrayIconBuilder::with_id("player")
                .icon(app.default_window_icon().ok_or("missing app icon")?.clone())
                .tooltip("BitChord")
                .menu(&menu)
                .show_menu_on_left_click(false)
                .on_menu_event(|app, event| match event.id.as_ref() {
                    "open" => restore(app),
                    "quit" => app.exit(0),
                    _ => {}
                })
                .on_tray_icon_event(|tray, event| {
                    if let TrayIconEvent::Click {
                        button: MouseButton::Left,
                        button_state: MouseButtonState::Up,
                        ..
                    } = event
                    {
                        restore(tray.app_handle());
                    }
                })
                .build(app)?
                .set_visible(settings.close_to_tray)?;

            WebviewWindowBuilder::from_config(app, &app.config().app.windows[0])?
                .on_navigation(local)
                .on_new_window(|_, _| NewWindowResponse::Deny)
                .initialization_script(include_str!("preload.js"))
                .build()?;
            Ok(())
        })
        .on_window_event(|window, event| {
            if let WindowEvent::CloseRequested { api, .. } = event {
                let profile = window.state::<Profile>();
                let hide = profile.settings.lock().is_ok_and(|s| s.close_to_tray);
                if hide && window.hide().is_ok() {
                    api.prevent_close();
                }
            }
        })
        .run(tauri::generate_context!())
        .expect("BitChord failed to start");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn main_window_never_navigates_to_external_content() {
        assert!(local(&"https://tauri.localhost/settings".parse().unwrap()));
        for url in [
            "https://tauri.localhost.example.org/",
            "https://tauri.localhost:444/",
            "https://tauri.localhost@example.org",
            "file:///etc/passwd",
            "http://tauri.localhost/",
        ] {
            assert!(!local(&url.parse().unwrap()));
        }
    }

    #[test]
    fn fullscreen_requires_boolean_payload() {
        assert!(matches!(
            serde_json::from_str::<Action>(r#"{"fullscreen":true}"#),
            Ok(Action::Fullscreen(true))
        ));
        assert!(serde_json::from_str::<Action>(r#"{"fullscreen":"true"}"#).is_err());
    }
}
