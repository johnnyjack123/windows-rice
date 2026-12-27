//! Smart search for the launcher: notes and photos by meaning, through the
//! Emberwick Runtime (docs/BACKEND.md, "Smarte Suche"). rice keeps no index of
//! its own; Emberwick reads only folders the user shared with rice.
//!
//! Opt-in: while `launcher.smartSearch` is off, no command contacts Emberwick
//! (not even its registry key). Only paths from recent results can be opened
//! or asked for a thumbnail, so the island can never make rice open an
//! arbitrary path.

use crate::blocking::blocking;
use crate::settings_window;
use crate::state::{AppState, Locked};
use rice_core::contract::{SmartContent, SmartFolder, SmartResult, SmartState, SmartStatus};
use rice_core::smart;
use rice_core::{BackendError, BackendResult, ErrorCode};
use rice_win::emberwick::{self, Client, Error};
use serde_json::json;
use std::collections::{HashMap, HashSet};
use std::path::Path;
use std::sync::Mutex;
use std::time::Duration;
use tauri::{AppHandle, Manager};

/// The first semantic search loads the models (a second or two).
const SEARCH_TIMEOUT: Duration = Duration::from_secs(8);
const LIST_TIMEOUT: Duration = Duration::from_secs(5);
/// Emberwick waits up to 2 minutes for the user's consent.
const CONSENT_TIMEOUT: Duration = Duration::from_secs(130);
/// Thumbnail edge in physical pixels: sharp at 150 % for the row's icon size.
const THUMBNAIL_SIZE: u32 = 96;
/// Paths remembered from results before the list starts over.
const MAX_REMEMBERED: usize = 2000;
const MAX_THUMBNAILS: usize = 300;

/// Smart search state shared by the commands.
#[derive(Default)]
pub struct Smart {
    /// Paths of recent results: the whitelist for opening and thumbnails.
    found: Mutex<HashSet<String>>,
    /// Thumbnails as PNG data URLs (None = Windows has none), kept for the session.
    thumbnails: Mutex<HashMap<String, Option<String>>>,
}

/// Maps a runtime failure to the error codes of the contract.
fn backend_error(error: Error) -> BackendError {
    match error {
        Error::NotInstalled => BackendError::not_supported("Emberwick is not installed"),
        Error::Timeout => BackendError::new(ErrorCode::Timeout, error.to_string()),
        Error::Rpc { code: -32010, message } => BackendError::access_denied(message),
        Error::Rpc { code: -32011, message } => BackendError::new(ErrorCode::Timeout, message),
        Error::Rpc { code: -32012 | -32008, message } => BackendError::not_supported(message),
        Error::Rpc { code: -32602 | -32003, message } => BackendError::invalid_args(message),
        other => BackendError::internal(other),
    }
}

/// Whether the user connected Emberwick (`launcher.smartSearch`).
fn connected(app: &AppHandle) -> bool {
    app.state::<AppState>().settings.locked().smart_search
}

fn require_connected(app: &AppHandle) -> BackendResult<()> {
    if connected(app) {
        Ok(())
    } else {
        Err(BackendError::not_supported("smart search is switched off"))
    }
}

/// `smart_status`.
pub async fn status(app: &AppHandle) -> BackendResult<SmartStatus> {
    if !connected(app) {
        return Ok(SmartStatus { state: SmartState::Off, folders: Vec::new(), problem: None });
    }
    blocking(|| Ok(read_status())).await
}

fn read_status() -> SmartStatus {
    if !emberwick::installed() {
        return SmartStatus { state: SmartState::NotInstalled, folders: Vec::new(), problem: None };
    }
    let answers = Client::connect().and_then(|mut client| {
        let list = client.call("index.list", json!({}), LIST_TIMEOUT)?;
        let status = client.call("runtime.status", json!({}), LIST_TIMEOUT)?;
        Ok((list, status))
    });
    match answers {
        Ok((list, status)) => {
            let folders = smart::folders(&list);
            let photos = folders.iter().any(|folder| folder.content.contains(&SmartContent::Photos));
            let problem = smart::module_problem(&status, photos);
            SmartStatus { state: SmartState::Ready, folders, problem }
        }
        Err(error) => {
            log::warn!("smart: no answer from Emberwick: {error}");
            SmartStatus { state: SmartState::Unreachable, folders: Vec::new(), problem: None }
        }
    }
}

/// `smart_search`: [] when switched off, for short queries and without Emberwick.
pub async fn search(app: &AppHandle, query: String) -> BackendResult<Vec<SmartResult>> {
    let Some(query) = smart::usable_query(&query).filter(|_| connected(app)) else {
        return Ok(Vec::new());
    };
    if !emberwick::installed() {
        return Ok(Vec::new());
    }
    let found = blocking(move || {
        let mut client = Client::connect().map_err(backend_error)?;
        match client.call("index.search", smart::search_params(&query, true), SEARCH_TIMEOUT) {
            Ok(answer) => Ok(smart::results(&answer, true)),
            // Models missing, broken or switched off: words still work.
            Err(Error::Rpc { code: -32001 | -32002 | -32008, .. }) => client
                .call("index.search", smart::search_params(&query, false), SEARCH_TIMEOUT)
                .map(|answer| smart::results(&answer, false))
                .map_err(backend_error),
            Err(error) => Err(backend_error(error)),
        }
    })
    .await?;
    let state = app.state::<AppState>();
    let mut remembered = state.smart.found.locked();
    if remembered.len() > MAX_REMEMBERED {
        remembered.clear();
    }
    remembered.extend(found.iter().map(|result| result.path.clone()));
    Ok(found)
}

fn check_found(app: &AppHandle, path: &str) -> BackendResult<()> {
    if app.state::<AppState>().smart.found.locked().contains(path) {
        Ok(())
    } else {
        Err(BackendError::not_found("no such search result"))
    }
}

/// `smart_open`: opens a result with its default app.
pub async fn open(app: &AppHandle, path: String) -> BackendResult<()> {
    check_found(app, &path)?;
    blocking(move || rice_win::shell::open(&path).map_err(|error| BackendError::not_found(error.to_string()))).await
}

/// `smart_thumbnail`: a photo's thumbnail from Windows' cache.
pub async fn thumbnail(app: &AppHandle, path: String) -> BackendResult<Option<String>> {
    check_found(app, &path)?;
    if let Some(url) = app.state::<AppState>().smart.thumbnails.locked().get(&path) {
        return Ok(url.clone());
    }
    let file = path.clone();
    let url = blocking(move || {
        Ok(rice_win::processes::thumbnail_rgba(Path::new(&file), THUMBNAIL_SIZE)
            .and_then(|(width, height, pixels)| rice_services::imaging::rgba_to_png_data_url(width, height, pixels).ok()))
    })
    .await?;
    let state = app.state::<AppState>();
    let mut thumbnails = state.smart.thumbnails.locked();
    if thumbnails.len() > MAX_THUMBNAILS {
        thumbnails.clear();
    }
    thumbnails.insert(path, url.clone());
    Ok(url)
}

/// `smart_add_folder`: picker, then Emberwick's consent; `None` when the picker was cancelled.
pub async fn add_folder(app: &AppHandle, kind: SmartContent, title: String) -> BackendResult<Option<SmartFolder>> {
    require_connected(app)?;
    if !emberwick::installed() {
        return Err(BackendError::not_supported("Emberwick is not installed"));
    }
    // The picker sits on the settings window, which stays disabled while it is open.
    let owner = app
        .get_webview_window(settings_window::LABEL)
        .and_then(|window| window.hwnd().ok())
        .map_or(0, |hwnd| hwnd.0 as isize);
    blocking(move || {
        let Some(folder) = rice_win::dialog::pick_folder(owner, &title) else {
            return Ok(None);
        };
        let mut client = Client::connect().map_err(backend_error)?;
        // Emberwick's consent dialog should come to the front, not blink in the taskbar.
        client.allow_foreground();
        let added = client
            .call("index.add_folder", json!({ "path": folder, "kind": kind.as_str() }), CONSENT_TIMEOUT)
            .map_err(backend_error)?;
        let index = added["index"].as_str().unwrap_or_default().to_owned();
        log::info!("smart: shared a folder for {}", kind.as_str());
        let list = client.call("index.list", json!({}), LIST_TIMEOUT).map_err(backend_error)?;
        Ok(smart::folders(&list).into_iter().find(|entry| entry.index == index))
    })
    .await
}

/// `smart_remove_folder`.
pub async fn remove_folder(app: &AppHandle, index: String, kind: SmartContent) -> BackendResult<()> {
    require_connected(app)?;
    if !emberwick::installed() {
        return Err(BackendError::not_supported("Emberwick is not installed"));
    }
    blocking(move || {
        let mut client = Client::connect().map_err(backend_error)?;
        client
            .call("index.remove", json!({ "index": index, "kind": kind.as_str() }), LIST_TIMEOUT)
            .map_err(backend_error)?;
        Ok(())
    })
    .await
}
