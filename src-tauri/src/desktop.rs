//! Window, tray and sign-in start behaviour.
use crate::err;
use serde::Deserialize;
use std::sync::{
    atomic::{AtomicBool, Ordering},
    Mutex,
};
use tauri::{
    menu::{Menu, MenuItem, PredefinedMenuItem},
    tray::{MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent},
    AppHandle, Emitter, Manager,
};

static CLOSE_TO_TRAY: AtomicBool = AtomicBool::new(false);
static TRAY: Mutex<Option<TrayIcon>> = Mutex::new(None);

pub fn show(app: &AppHandle) {
    if let Some(window) = app.get_window("main") {
        let _ = window.show();
        let _ = window.unminimize();
        let _ = window.set_focus();
    }
}

#[derive(Deserialize)]
pub struct Recent {
    id: String,
    title: String,
}

fn menu(app: &AppHandle, recent: &[Recent]) -> tauri::Result<Menu<tauri::Wry>> {
    let menu = Menu::new(app)?;
    menu.append(&MenuItem::with_id(app, "open", "Open SlopLauncher", true, None::<&str>)?)?;
    if !recent.is_empty() {
        menu.append(&PredefinedMenuItem::separator(app)?)?;
        for game in recent.iter().take(8) {
            // "&" marks a mnemonic in Windows menus.
            let title = game.title.replace('&', "&&");
            menu.append(&MenuItem::with_id(app, format!("play:{}", game.id), title, true, None::<&str>)?)?;
        }
    }
    menu.append(&PredefinedMenuItem::separator(app)?)?;
    menu.append(&MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)?)?;
    Ok(menu)
}

/// Creates, updates or removes the tray icon. The window only hides on close
/// while an icon exists to bring it back.
#[tauri::command]
pub async fn set_tray(enabled: bool, recent: Vec<Recent>, app: AppHandle) -> Result<(), String> {
    let mut tray = TRAY.lock().map_err(err)?;
    if !enabled {
        CLOSE_TO_TRAY.store(false, Ordering::SeqCst);
        if let Some(icon) = tray.take() {
            let _ = app.remove_tray_by_id(icon.id());
            show(&app);
        }
        return Ok(());
    }
    let items = menu(&app, &recent).map_err(err)?;
    if let Some(icon) = tray.as_ref() {
        icon.set_menu(Some(items)).map_err(err)?;
    } else {
        let mut builder = TrayIconBuilder::with_id("main")
            .tooltip("SlopLauncher")
            .menu(&items)
            .show_menu_on_left_click(false)
            .on_menu_event(|app, event| match event.id().as_ref() {
                "open" => show(app),
                "quit" => app.exit(0),
                id => {
                    if let Some(game) = id.strip_prefix("play:") {
                        let _ = app.emit_to("main", "tray-play", game);
                    }
                }
            })
            .on_tray_icon_event(|icon, event| {
                if let TrayIconEvent::Click { button: MouseButton::Left, button_state: MouseButtonState::Up, .. } = event {
                    show(icon.app_handle());
                }
            });
        if let Some(image) = app.default_window_icon() {
            builder = builder.icon(image.clone());
        }
        *tray = Some(builder.build(&app).map_err(err)?);
    }
    CLOSE_TO_TRAY.store(true, Ordering::SeqCst);
    Ok(())
}

pub fn on_window_event(window: &tauri::Window, event: &tauri::WindowEvent) {
    if window.label() != "main" {
        return;
    }
    if let tauri::WindowEvent::CloseRequested { api, .. } = event {
        if CLOSE_TO_TRAY.load(Ordering::SeqCst) {
            api.prevent_close();
            let _ = window.hide();
        }
    }
}

#[tauri::command]
pub async fn minimize_window(app: AppHandle) -> Result<(), String> {
    match app.get_window("main") {
        Some(window) => window.minimize().map_err(err),
        None => Ok(()),
    }
}

#[tauri::command]
pub async fn show_window(app: AppHandle) {
    show(&app);
}

#[cfg(windows)]
const RUN_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";

#[tauri::command]
pub async fn start_with_windows() -> Result<bool, String> {
    #[cfg(windows)]
    {
        use winreg::{enums::HKEY_CURRENT_USER, RegKey};
        let key = RegKey::predef(HKEY_CURRENT_USER).open_subkey(RUN_KEY).map_err(err)?;
        Ok(key.get_value::<String, _>("SlopLauncher").is_ok())
    }
    #[cfg(not(windows))]
    Ok(false)
}

#[tauri::command]
pub async fn set_start_with_windows(enabled: bool) -> Result<(), String> {
    #[cfg(windows)]
    {
        use winreg::{enums::HKEY_CURRENT_USER, RegKey};
        if cfg!(debug_assertions) {
            return Err("Start with Windows is available in the release build.".into());
        }
        let (key, _) = RegKey::predef(HKEY_CURRENT_USER).create_subkey(RUN_KEY).map_err(err)?;
        if enabled {
            let executable = std::env::current_exe().map_err(err)?;
            key.set_value("SlopLauncher", &format!("\"{}\"", executable.display())).map_err(err)
        } else {
            match key.delete_value("SlopLauncher") {
                Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(err(e)),
                _ => Ok(()),
            }
        }
    }
    #[cfg(not(windows))]
    {
        let _ = enabled;
        Err("Start with Windows is available on Windows.".into())
    }
}

/// Big picture mode takes the whole screen and gives the window back after.
#[tauri::command]
pub fn set_fullscreen(window: tauri::Window, on: bool) -> Result<(), String> {
    window.set_fullscreen(on).map_err(|e| e.to_string())?;
    // Keys and controllers only reach a focused window.
    let _ = window.set_focus();
    Ok(())
}
