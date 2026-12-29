//! Global shortcuts: one toggles the panel (`settings.island.hotkey`), one
//! opens the quick search (`settings.island.launcherHotkey`). Which of them
//! work goes to the settings window (`hotkey_status`, `hotkeys://status`), so
//! a combination another program holds (Emberwick's search window on
//! Alt+Space, say) does not fail silently.

use crate::state::{AppState, Locked};
use rice_core::contract::{HotkeyState, HotkeyStatus, events};
use std::sync::Mutex;
use tauri::plugin::TauriPlugin;
use tauri::{AppHandle, Emitter, Manager, Wry};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, Shortcut, ShortcutState};

/// The registered launcher shortcut; every other one toggles the panel.
static LAUNCHER: Mutex<Option<Shortcut>> = Mutex::new(None);
/// Outcome of the last registration.
static STATUS: Mutex<HotkeyStatus> = Mutex::new(HotkeyStatus::OFF);

/// The plugin, wired to send `island://toggle` or `island://launcher` on key press.
pub fn plugin() -> TauriPlugin<Wry> {
    tauri_plugin_global_shortcut::Builder::new()
        .with_handler(|app, shortcut, event| {
            if event.state == ShortcutState::Pressed {
                let launcher = LAUNCHER.locked().as_ref() == Some(shortcut);
                let _ = app.emit(if launcher { events::ISLAND_LAUNCHER } else { events::ISLAND_TOGGLE }, ());
            }
        })
        .build()
}

/// Replaces the registered shortcuts and reports which work (`hotkeys://status`).
/// An empty shortcut means none (switched off). A taken or malformed shortcut is
/// never fatal: another app may own it.
pub fn register(app: &AppHandle, island: &str, launcher: &str) {
    let shortcuts = app.global_shortcut();
    if let Err(error) = shortcuts.unregister_all() {
        log::warn!("hotkey: could not release the old shortcuts: {error}");
    }
    let (launcher_state, launcher_shortcut) = bind(app, launcher, None);
    *LAUNCHER.locked() = launcher_shortcut;
    let (panel_state, _) = bind(app, island, launcher_shortcut);
    let status = HotkeyStatus { panel: panel_state, launcher: launcher_state };
    *STATUS.locked() = status;
    let _ = app.emit(events::HOTKEYS_STATUS, status);
}

/// Outcome of the last registration (`hotkey_status`).
pub fn status() -> HotkeyStatus {
    *STATUS.locked()
}

/// Registers the shortcuts of the current settings again (`hotkey_retry`):
/// the program that held one may have let it go.
pub fn retry(app: &AppHandle) -> HotkeyStatus {
    let (island, launcher) = {
        let state = app.state::<AppState>();
        let settings = state.settings.locked();
        (settings.hotkey.clone(), settings.launcher_hotkey.clone())
    };
    register(app, &island, &launcher);
    status()
}

/// Registers one shortcut unless it is empty, malformed or `rice_own`, the
/// combination rice registered for the launcher already.
fn bind(app: &AppHandle, accelerator: &str, rice_own: Option<Shortcut>) -> (HotkeyState, Option<Shortcut>) {
    if accelerator.is_empty() {
        return (HotkeyState::Off, None);
    }
    let shortcut: Shortcut = match accelerator.parse() {
        Ok(shortcut) => shortcut,
        Err(error) => {
            log::warn!("hotkey: {accelerator} is not a shortcut: {error}");
            return (HotkeyState::Invalid, None);
        }
    };
    if rice_own == Some(shortcut) {
        log::warn!("hotkey: {accelerator} already opens the quick search");
        return (HotkeyState::Duplicate, None);
    }
    match app.global_shortcut().register(shortcut) {
        Ok(()) => {
            log::info!("hotkey: {accelerator}");
            (HotkeyState::Active, Some(shortcut))
        }
        Err(error) => {
            log::warn!("hotkey: {accelerator} not registered: {error}");
            (HotkeyState::Taken, None)
        }
    }
}
