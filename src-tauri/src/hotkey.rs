//! Global shortcuts: one toggles the panel (`settings.island.hotkey`), one
//! opens the app launcher (`settings.island.launcherHotkey`).

use crate::state::Locked;
use rice_core::contract::events;
use std::sync::Mutex;
use tauri::plugin::TauriPlugin;
use tauri::{AppHandle, Emitter, Wry};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, Shortcut, ShortcutState};

/// The registered launcher shortcut; every other one toggles the panel.
static LAUNCHER: Mutex<Option<Shortcut>> = Mutex::new(None);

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

/// Replaces the registered shortcuts. An empty shortcut means none (switched off).
/// A taken or malformed shortcut is logged, never fatal (another app may own it).
pub fn register(app: &AppHandle, island: &str, launcher: &str) {
    let shortcuts = app.global_shortcut();
    if let Err(error) = shortcuts.unregister_all() {
        log::warn!("hotkey: could not release the old shortcuts: {error}");
    }
    let launcher = if launcher.is_empty() { None } else { bind(app, launcher) };
    *LAUNCHER.locked() = launcher;
    if !island.is_empty() {
        bind(app, island);
    }
}

fn bind(app: &AppHandle, accelerator: &str) -> Option<Shortcut> {
    let shortcut: Shortcut = match accelerator.parse() {
        Ok(shortcut) => shortcut,
        Err(error) => {
            log::warn!("hotkey: {accelerator} is not a shortcut: {error}");
            return None;
        }
    };
    match app.global_shortcut().register(shortcut) {
        Ok(()) => {
            log::info!("hotkey: {accelerator}");
            Some(shortcut)
        }
        Err(error) => {
            log::warn!("hotkey: {accelerator} not registered: {error}");
            None
        }
    }
}
