//! The icon in the notification area. A left click opens or closes the
//! control centre; its menu also opens the settings and quits rice. The menu
//! texts come from the island (`app_tray_labels`), which knows the language,
//! so the icon has no menu until the island has loaded.

use crate::settings_window;
use crate::webview::TITLE;
use rice_core::contract::{TrayLabels, events};
use rice_core::{BackendError, BackendResult};
use tauri::menu::{Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Emitter};

const ID: &str = "rice";
const CONTROL_CENTER: &str = "control-center";
const SETTINGS: &str = "settings";
const QUIT: &str = "quit";

/// Adds the icon. A failure is logged: rice still works without it.
pub fn start(app: &AppHandle) {
    let built = TrayIconBuilder::with_id(ID)
        .icon(tauri::include_image!("icons/32x32.png"))
        .tooltip(TITLE)
        .show_menu_on_left_click(false)
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click { button: MouseButton::Left, button_state: MouseButtonState::Up, .. } = event {
                toggle_control_center(tray.app_handle());
            }
        })
        .on_menu_event(|app, event| match event.id().as_ref() {
            CONTROL_CENTER => toggle_control_center(app),
            SETTINGS => {
                if let Err(error) = settings_window::open(app, None) {
                    log::warn!("tray: could not open the settings: {error}");
                }
            }
            // `RunEvent::Exit` restores Windows' banners, as with `app_quit`.
            QUIT => app.exit(0),
            _ => {}
        })
        .build(app);
    if let Err(error) = built {
        log::warn!("tray: could not add the icon: {error}");
    }
}

/// `app_tray_labels`: (re)builds the menu in the island's language.
pub fn set_labels(app: &AppHandle, labels: &TrayLabels) -> BackendResult<()> {
    let Some(tray) = app.tray_by_id(ID) else {
        return Ok(());
    };
    let item = |id: &str, text: &str| MenuItem::with_id(app, id, text, true, None::<&str>);
    let menu = Menu::with_items(
        app,
        &[
            &item(CONTROL_CENTER, &labels.control_center).map_err(BackendError::internal)?,
            &item(SETTINGS, &labels.settings).map_err(BackendError::internal)?,
            &PredefinedMenuItem::separator(app).map_err(BackendError::internal)?,
            &item(QUIT, &labels.quit).map_err(BackendError::internal)?,
        ],
    )
    .map_err(BackendError::internal)?;
    tray.set_menu(Some(menu)).map_err(BackendError::internal)
}

/// Same as the island hotkey.
fn toggle_control_center(app: &AppHandle) {
    let _ = app.emit(events::ISLAND_TOGGLE, ());
}
