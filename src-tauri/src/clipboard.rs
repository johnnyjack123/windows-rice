//! Clipboard history and Screenshots folder (docs/BACKEND.md §4 "Zwischenablage").
//!
//! The history lives in memory only. Copied pictures are PNG files in
//! `%LOCALAPPDATA%\rice\clipboard`, so they can be dragged out like any file;
//! the folder is emptied at start and when rice quits. Screenshots are only
//! read: rice lists the newest files of Windows' Screenshots folder and
//! accepts no other paths.

use crate::blocking::blocking;
use crate::island;
use crate::state::{AppState, Locked};
use rice_core::clipboard::{ClipContent, ClipHistory, SCREENSHOTS_SHOWN, TEXT_MAX_BYTES, is_screenshot_name};
use rice_core::contract::{ClipEntry, Screenshot, events};
use rice_core::time::{iso_local, now_iso};
use rice_core::{BackendError, BackendResult};
use rice_services::imaging::{self, ClipImage};
use rice_services::watch::{WatchGuard, watch};
use rice_win::clipboard::{ClipData, ClipWrite};
use std::collections::HashMap;
use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use tauri::{AppHandle, Emitter, Manager};

/// Edge of the previews in physical px: sharp in the panel's grid at 200 %.
const PREVIEW_SIZE: u32 = 256;
/// The Snipping Tool writes a screenshot in several steps.
const SCREENSHOTS_DEBOUNCE: Duration = Duration::from_millis(400);
/// A screenshot counts as new only this long after it was written, so moving
/// old pictures into the folder announces nothing.
const FRESH: Duration = Duration::from_secs(20);

/// Clipboard state shared by the commands and the listener.
#[derive(Default)]
pub struct Clipboard {
    history: Mutex<ClipHistory>,
    /// Where copied pictures are saved (set at start).
    images: Mutex<Option<PathBuf>>,
    /// Previews of copied pictures by entry id (None = Windows made none).
    previews: Mutex<HashMap<String, Option<String>>>,
    /// Windows' Screenshots folder, whether it exists yet or not.
    folder: Mutex<Option<PathBuf>>,
    /// The last listing: the whitelist of the `screenshots_*` commands.
    screenshots: Mutex<Vec<Screenshot>>,
    /// Previews by file name and time (a file written again gets a new one).
    shot_previews: Mutex<HashMap<(String, String), Option<String>>>,
    watch: Mutex<Option<WatchGuard>>,
}

/// Empties the pictures folder and starts listening and watching.
pub fn start(app: &AppHandle) {
    match app.path().local_data_dir() {
        Ok(base) => {
            // Development builds keep their own folder: both may run at once.
            let dir = base.join("rice").join(if cfg!(debug_assertions) { "clipboard-dev" } else { "clipboard" });
            let _ = std::fs::remove_dir_all(&dir);
            match std::fs::create_dir_all(&dir) {
                Ok(()) => *app.state::<AppState>().clipboard.images.locked() = Some(dir),
                Err(error) => log::warn!("clipboard: no folder for pictures: {error}"),
            }
        }
        Err(error) => log::warn!("clipboard: no local data folder: {error}"),
    }
    let handle = app.clone();
    if let Err(error) = rice_win::clipboard::listen(move |data| on_copied(&handle, data)) {
        log::error!("clipboard: listener: {error}");
    }
    let folder = rice_win::clipboard::screenshots_folder();
    *app.state::<AppState>().clipboard.folder.locked() = folder.clone();
    match folder {
        Some(folder) => watch_screenshots(app, &folder),
        None => log::warn!("clipboard: Windows knows no Screenshots folder"),
    }
}

/// Deletes the saved pictures (rice quits).
pub fn shutdown(app: &AppHandle) {
    if let Some(dir) = app.state::<AppState>().clipboard.images.locked().take() {
        let _ = std::fs::remove_dir_all(dir);
    }
}

/// Forgets everything (the history was switched off).
pub fn forget(app: &AppHandle) {
    let items = app.state::<AppState>().clipboard.history.locked().clear();
    discard(app, items.into_iter().map(|item| item.content).collect());
    emit_history(app);
}

fn on_copied(app: &AppHandle, data: ClipData) {
    let state = app.state::<AppState>();
    if !state.settings.locked().clipboard_history {
        return;
    }
    let content = match data {
        ClipData::Text(text) if text.trim().is_empty() || text.len() > TEXT_MAX_BYTES => return,
        ClipData::Text(text) => ClipContent::Text(text),
        ClipData::Files(paths) => ClipContent::Files(paths),
        ClipData::Png(bytes) => match save_image(app, imaging::png_image(bytes)) {
            Some(content) => content,
            None => return,
        },
        ClipData::Dib(bytes) => match save_image(app, imaging::dib_image(&bytes)) {
            Some(content) => content,
            None => return,
        },
    };
    let unused = state.clipboard.history.locked().add(content, now_iso());
    discard(app, unused);
    emit_history(app);
}

/// Saves a copied picture as a file with a readable name (it keeps that name
/// when dragged out).
fn save_image(app: &AppHandle, image: Result<ClipImage, String>) -> Option<ClipContent> {
    let image = image.map_err(|error| log::info!("clipboard: unreadable picture: {error}")).ok()?;
    let dir = app.state::<AppState>().clipboard.images.locked().clone()?;
    let stem = format!("rice {}", chrono::Local::now().format("%Y-%m-%d %H-%M-%S"));
    let file = (1..)
        .map(|n| dir.join(if n == 1 { format!("{stem}.png") } else { format!("{stem} ({n}).png") }))
        .find(|path| !path.exists())?;
    if let Err(error) = std::fs::write(&file, &image.png) {
        log::warn!("clipboard: could not save a picture: {error}");
        return None;
    }
    let mut hasher = DefaultHasher::new();
    image.png.hash(&mut hasher);
    Some(ClipContent::Image { file, width: image.width, height: image.height, hash: hasher.finish() })
}

/// Deletes the files of pictures that left the history and their previews.
fn discard(app: &AppHandle, contents: Vec<ClipContent>) {
    for content in contents {
        if let ClipContent::Image { file, .. } = content {
            let _ = std::fs::remove_file(file);
        }
    }
    let clipboard = &app.state::<AppState>().clipboard;
    let history = clipboard.history.locked();
    clipboard.previews.locked().retain(|id, _| history.get(id).is_some());
}

fn emit_history(app: &AppHandle) {
    let _ = app.emit(events::CLIPBOARD_CHANGED, list(app));
}

fn content(app: &AppHandle, id: &str) -> BackendResult<ClipContent> {
    let state = app.state::<AppState>();
    let history = state.clipboard.history.locked();
    history.get(id).map(|item| item.content.clone()).ok_or_else(|| BackendError::not_found("no such clipboard entry"))
}

/// `clipboard_list`: newest first.
pub fn list(app: &AppHandle) -> Vec<ClipEntry> {
    app.state::<AppState>().clipboard.history.locked().entries()
}

/// `clipboard_preview`: a copied picture, small.
pub async fn preview(app: &AppHandle, id: String) -> BackendResult<Option<String>> {
    let ClipContent::Image { file, .. } = content(app, &id)? else {
        return Ok(None);
    };
    if let Some(url) = app.state::<AppState>().clipboard.previews.locked().get(&id) {
        return Ok(url.clone());
    }
    let url = blocking(move || Ok(preview_of(&file))).await?;
    app.state::<AppState>().clipboard.previews.locked().insert(id, url.clone());
    Ok(url)
}

fn preview_of(file: &Path) -> Option<String> {
    let (width, height, rgba) = rice_win::processes::thumbnail_rgba(file, PREVIEW_SIZE)?;
    imaging::rgba_to_preview_data_url(width, height, rgba).map_err(|error| log::info!("clipboard: preview: {error}")).ok()
}

/// `clipboard_copy`: puts an entry back on the clipboard; it moves to the top.
pub async fn copy(app: &AppHandle, id: String) -> BackendResult<()> {
    let content = content(app, &id)?;
    let written = content.clone();
    blocking(move || {
        match &written {
            ClipContent::Text(text) => rice_win::clipboard::write(&ClipWrite::Text(text)),
            ClipContent::Files(paths) => rice_win::clipboard::write(&ClipWrite::Files(paths)),
            ClipContent::Image { file, .. } => {
                let png = std::fs::read(file).map_err(|error| BackendError::not_found(error.to_string()))?;
                let dib = imaging::file_to_dib(&png).map_err(BackendError::internal)?;
                rice_win::clipboard::write(&ClipWrite::Image { png: &png, dib: &dib })
            }
        }
        .map_err(BackendError::internal)
    })
    .await?;
    // rice's own writes do not reach the listener: move the entry up here.
    let unused = app.state::<AppState>().clipboard.history.locked().add(content, now_iso());
    discard(app, unused);
    emit_history(app);
    Ok(())
}

/// `clipboard_remove`
pub fn remove(app: &AppHandle, id: &str) -> BackendResult<()> {
    let item = app.state::<AppState>().clipboard.history.locked().remove(id);
    let item = item.ok_or_else(|| BackendError::not_found("no such clipboard entry"))?;
    discard(app, vec![item.content]);
    emit_history(app);
    Ok(())
}

/// `clipboard_drag`: a copied picture or file leaves rice by drag and drop.
pub fn drag(app: &AppHandle, id: &str) -> BackendResult<()> {
    let path = match content(app, id)? {
        ClipContent::Image { file, .. } => file,
        ClipContent::Files(paths) if paths.len() == 1 && paths[0].exists() => paths[0].clone(),
        _ => return Err(BackendError::not_supported("only pictures and single files can be dragged")),
    };
    drag_path(app, path)
}

/// Starts the drag on the UI thread, which owns the island window.
fn drag_path(app: &AppHandle, path: PathBuf) -> BackendResult<()> {
    let window = app.get_webview_window(island::LABEL).ok_or_else(|| BackendError::not_found("no island window"))?;
    let hwnd = window.hwnd().map_err(BackendError::internal)?.0 as isize;
    app.run_on_main_thread(move || {
        if let Err(error) = rice_win::clipboard::drag_file(hwnd, &path) {
            log::info!("clipboard: drag: {error}");
        }
    })
    .map_err(BackendError::internal)
}

// ── Screenshots ─────────────────────────────────────────────────────────────

/// Watches the Screenshots folder; until Windows creates it, its parent.
fn watch_screenshots(app: &AppHandle, folder: &Path) {
    let handle = app.clone();
    let guard = if folder.is_dir() {
        watch(folder, false, SCREENSHOTS_DEBOUNCE, |_| true, move || {
            rescan(&handle, true);
        })
    } else if let Some(parent) = folder.parent().filter(|p| p.is_dir()) {
        let target = folder.to_path_buf();
        watch(parent, false, SCREENSHOTS_DEBOUNCE, |_| true, move || {
            if target.is_dir() {
                let next = handle.clone();
                let target = target.clone();
                // Replacing the watch drops this watcher: do it off its thread.
                std::thread::spawn(move || {
                    watch_screenshots(&next, &target);
                    rescan(&next, true);
                });
            }
        })
    } else {
        return;
    };
    match guard {
        Ok(guard) => *app.state::<AppState>().clipboard.watch.locked() = Some(guard),
        Err(error) => log::warn!("clipboard: watch screenshots: {error}"),
    }
}

/// The newest pictures of the folder with their modification times.
fn scan(folder: &Path) -> Vec<(Screenshot, SystemTime)> {
    let Ok(entries) = std::fs::read_dir(folder) else {
        return Vec::new();
    };
    let mut found: Vec<(String, SystemTime)> = entries
        .filter_map(Result::ok)
        .filter_map(|entry| {
            let name = entry.file_name().into_string().ok().filter(|n| is_screenshot_name(n))?;
            let meta = entry.metadata().ok().filter(std::fs::Metadata::is_file)?;
            Some((name, meta.modified().ok()?))
        })
        .collect();
    found.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    found.truncate(SCREENSHOTS_SHOWN);
    found
        .into_iter()
        .map(|(name, modified)| {
            let ms = modified.duration_since(UNIX_EPOCH).map_or(0, |d| i64::try_from(d.as_millis()).unwrap_or(i64::MAX));
            (Screenshot { id: name, time: iso_local(ms) }, modified)
        })
        .collect()
}

/// Reads the folder again; with `announce`, reports changes and a fresh screenshot.
fn rescan(app: &AppHandle, announce: bool) -> Vec<Screenshot> {
    let clipboard = &app.state::<AppState>().clipboard;
    let Some(folder) = clipboard.folder.locked().clone() else {
        return Vec::new();
    };
    let found = scan(&folder);
    let list: Vec<Screenshot> = found.iter().map(|(shot, _)| shot.clone()).collect();
    let previous = std::mem::replace(&mut *clipboard.screenshots.locked(), list.clone());
    clipboard.shot_previews.locked().retain(|(id, time), _| list.iter().any(|s| &s.id == id && &s.time == time));
    if announce && previous != list {
        let _ = app.emit(events::SCREENSHOTS_CHANGED, &list);
        if let Some((newest, modified)) = found.first() {
            let fresh = modified.elapsed().is_ok_and(|age| age < FRESH);
            if fresh && !previous.iter().any(|s| s.id == newest.id && s.time == newest.time) {
                let _ = app.emit(events::SCREENSHOTS_ADDED, newest);
            }
        }
    }
    list
}

/// Path of a listed screenshot; anything else is refused.
fn screenshot_path(app: &AppHandle, id: &str) -> BackendResult<(PathBuf, String)> {
    let clipboard = &app.state::<AppState>().clipboard;
    let listed = clipboard.screenshots.locked().iter().find(|s| s.id == id).map(|s| s.time.clone());
    match (listed, clipboard.folder.locked().as_ref()) {
        (Some(time), Some(folder)) if is_screenshot_name(id) => Ok((folder.join(id), time)),
        _ => Err(BackendError::not_found("no such screenshot")),
    }
}

/// `screenshots_list`: the newest screenshots, read afresh.
pub fn screenshots(app: &AppHandle) -> Vec<Screenshot> {
    rescan(app, false)
}

/// `screenshots_preview`
pub async fn screenshot_preview(app: &AppHandle, id: String) -> BackendResult<Option<String>> {
    let (path, time) = screenshot_path(app, &id)?;
    let key = (id, time);
    if let Some(url) = app.state::<AppState>().clipboard.shot_previews.locked().get(&key) {
        return Ok(url.clone());
    }
    let url = blocking(move || Ok(preview_of(&path))).await?;
    app.state::<AppState>().clipboard.shot_previews.locked().insert(key, url.clone());
    Ok(url)
}

/// `screenshots_copy`: the picture onto the clipboard, ready to paste.
pub async fn screenshot_copy(app: &AppHandle, id: String) -> BackendResult<()> {
    let (path, _) = screenshot_path(app, &id)?;
    blocking(move || {
        let bytes = std::fs::read(&path).map_err(|error| BackendError::not_found(error.to_string()))?;
        let png = imaging::to_png(&bytes).map_err(BackendError::internal)?;
        let dib = imaging::file_to_dib(&bytes).map_err(BackendError::internal)?;
        rice_win::clipboard::write(&ClipWrite::Image { png: &png, dib: &dib }).map_err(BackendError::internal)
    })
    .await
}

/// `screenshots_open`: opens the picture in its default app.
pub async fn screenshot_open(app: &AppHandle, id: String) -> BackendResult<()> {
    let (path, _) = screenshot_path(app, &id)?;
    open_path(path).await
}

/// `screenshots_open_folder`
pub async fn open_folder(app: &AppHandle) -> BackendResult<()> {
    let folder = app.state::<AppState>().clipboard.folder.locked().clone();
    match folder.filter(|f| f.is_dir()) {
        Some(folder) => open_path(folder).await,
        None => Err(BackendError::not_found("the Screenshots folder does not exist yet")),
    }
}

async fn open_path(path: PathBuf) -> BackendResult<()> {
    blocking(move || {
        let target = path.to_str().ok_or_else(|| BackendError::invalid_args("path is not valid Unicode"))?.to_owned();
        rice_win::shell::open(&target).map_err(|error| BackendError::not_found(error.to_string()))
    })
    .await
}

/// `screenshots_drag`
pub fn screenshot_drag(app: &AppHandle, id: &str) -> BackendResult<()> {
    let (path, _) = screenshot_path(app, id)?;
    drag_path(app, path)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lists_the_newest_pictures_only() {
        let dir = std::env::temp_dir().join(format!("rice-shots-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("sub.png")).unwrap();
        for (i, name) in ["old.png", "notes.txt", "new.jpg"].iter().enumerate() {
            std::fs::write(dir.join(name), [0u8]).unwrap();
            let time = SystemTime::now() - Duration::from_secs(100 - i as u64 * 10);
            std::fs::File::options().write(true).open(dir.join(name)).unwrap().set_modified(time).unwrap();
        }
        let names: Vec<String> = scan(&dir).into_iter().map(|(s, _)| s.id).collect();
        assert_eq!(names, ["new.jpg", "old.png"]);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
