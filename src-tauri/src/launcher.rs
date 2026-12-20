//! App launcher: the Start menu's apps, their icons, and starting them.
//!
//! Only ids from the last listing can be started or asked for an icon, so the
//! island can never make rice open an arbitrary path or URI.

use crate::blocking::blocking;
use crate::state::{AppState, Locked};
use rice_core::contract::LauncherApp;
use rice_core::launcher::{Usage, dedupe, is_listed};
use rice_core::{BackendError, BackendResult};
use rice_services::fsutil::atomic_write;
use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::sync::Mutex;
use tauri::{AppHandle, Manager};

/// Icon edge in physical pixels: sharp at 150 % scaling for the row's icon size.
const ICON_SIZE: u32 = 48;

/// Launcher state shared by the commands.
#[derive(Default)]
pub struct Launcher {
    /// Ids of the last listing: the whitelist for icons and launches.
    listed: Mutex<HashSet<String>>,
    /// PNG data URLs (None = Windows has no icon), kept for the session.
    icons: Mutex<HashMap<String, Option<String>>>,
    /// Launch counts; read from disk on first use.
    usage: Mutex<Option<Usage>>,
}

fn usage_file(app: &AppHandle) -> PathBuf {
    app.state::<AppState>().paths.config_dir.join("launcher.json")
}

/// Runs `work` with the launch counts, loading them first if needed.
fn with_usage<T>(app: &AppHandle, work: impl FnOnce(&mut Usage) -> T) -> T {
    let state = app.state::<AppState>();
    let mut usage = state.launcher.usage.locked();
    let usage = usage.get_or_insert_with(|| Usage::from_json(&std::fs::read_to_string(usage_file(app)).unwrap_or_default()));
    work(usage)
}

/// `launcher_apps`: reads the Start menu afresh.
pub async fn apps(app: &AppHandle) -> BackendResult<Vec<LauncherApp>> {
    let entries = blocking(|| rice_win::apps::list().map_err(BackendError::internal)).await?;
    let entries = dedupe(entries.into_iter().filter(|(id, name)| is_listed(id, name)).collect());
    let apps: Vec<LauncherApp> = with_usage(app, |usage| {
        entries.into_iter().map(|(id, name)| LauncherApp { launches: usage.count(&id), id, name }).collect()
    });
    *app.state::<AppState>().launcher.listed.locked() = apps.iter().map(|a| a.id.clone()).collect();
    Ok(apps)
}

fn check_listed(app: &AppHandle, id: &str) -> BackendResult<()> {
    if app.state::<AppState>().launcher.listed.locked().contains(id) {
        Ok(())
    } else {
        Err(BackendError::not_found("no such app in the launcher"))
    }
}

/// `launcher_icon`: the app's icon as a PNG data URL, cached.
pub async fn icon(app: &AppHandle, id: String) -> BackendResult<Option<String>> {
    check_listed(app, &id)?;
    if let Some(url) = app.state::<AppState>().launcher.icons.locked().get(&id) {
        return Ok(url.clone());
    }
    let aumid = id.clone();
    let url = blocking(move || {
        Ok(rice_win::processes::app_icon_rgba(&aumid, ICON_SIZE)
            .and_then(|(width, height, pixels)| rice_services::imaging::rgba_to_png_data_url(width, height, pixels).ok()))
    })
    .await?;
    app.state::<AppState>().launcher.icons.locked().insert(id, url.clone());
    Ok(url)
}

/// `launcher_launch`: starts a listed app and counts the start.
pub async fn launch(app: &AppHandle, id: String) -> BackendResult<()> {
    check_listed(app, &id)?;
    let aumid = id.clone();
    blocking(move || rice_win::shell::open_app(&aumid).map_err(|error| BackendError::not_found(error.to_string()))).await?;
    let text = with_usage(app, |usage| {
        usage.record(&id);
        serde_json::to_vec(usage)
    });
    match text {
        Ok(bytes) => {
            if let Err(error) = atomic_write(&usage_file(app), &bytes) {
                log::warn!("launcher: could not save launch counts: {error}");
            }
        }
        Err(error) => log::warn!("launcher: could not encode launch counts: {error}"),
    }
    Ok(())
}
