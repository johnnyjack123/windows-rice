//! Files and folders by name in the quick search, from the Windows Search
//! index (docs/BACKEND.md, "Dateien nach Namen"). Local only: rice asks the
//! index Windows keeps anyway and contacts no other program.
//!
//! `launcher.files` switches it off. Only paths from recent results can be
//! opened, so the island can never make rice open an arbitrary path.

use crate::blocking::blocking;
use crate::state::{AppState, Locked};
use rice_core::contract::FileResult;
use rice_core::{BackendError, BackendResult, files, time};
use std::collections::HashSet;
use std::sync::Mutex;
use tauri::{AppHandle, Manager};

/// Rows asked from the index; hidden and program files are dropped afterwards.
const INDEX_ROWS: usize = 24;
/// Hits returned; the island shows fewer and drops those Emberwick found too.
const MAX_HITS: usize = 8;
/// Paths remembered from results before the list starts over.
const MAX_REMEMBERED: usize = 2000;

/// File search state shared by the commands.
#[derive(Default)]
pub struct Files {
    /// Paths of recent results: the whitelist for opening.
    found: Mutex<HashSet<String>>,
}

/// `files_search`: [] when switched off, for short queries and without Windows Search.
pub async fn search(app: &AppHandle, query: String) -> BackendResult<Vec<FileResult>> {
    if !app.state::<AppState>().settings.locked().file_search {
        return Ok(Vec::new());
    }
    let Some(sql) = files::sql(&query, INDEX_ROWS) else {
        return Ok(Vec::new());
    };
    let found = blocking(move || {
        let hits = match rice_win::winsearch::query(&sql, INDEX_ROWS) {
            Ok(hits) => hits,
            Err(error) => {
                // Windows Search switched off or missing: no file results, nothing to report.
                log::debug!("files: no answer from Windows Search: {error}");
                return Ok(Vec::new());
            }
        };
        let home = std::env::var("USERPROFILE").ok();
        Ok(hits
            .into_iter()
            .filter_map(|hit| {
                let path = files::path_from_url(&hit.url)?;
                files::listed(&path, hit.attributes).then(|| FileResult {
                    kind: if files::is_folder(hit.attributes) { "folder" } else { "file" },
                    name: files::name(&path, &hit.display),
                    location: files::location(&path, &hit.display, home.as_deref()),
                    modified: time::windows_ticks_to_unix_ms(hit.modified).map(time::iso_local),
                    path,
                })
            })
            .take(MAX_HITS)
            .collect::<Vec<_>>())
    })
    .await?;
    let state = app.state::<AppState>();
    let mut remembered = state.files.found.locked();
    if remembered.len() > MAX_REMEMBERED {
        remembered.clear();
    }
    remembered.extend(found.iter().map(|result| result.path.clone()));
    Ok(found)
}

/// `files_open`: opens a result with its default app (a folder in Explorer).
pub async fn open(app: &AppHandle, path: String) -> BackendResult<()> {
    if !app.state::<AppState>().files.found.locked().contains(&path) {
        return Err(BackendError::not_found("no such search result"));
    }
    blocking(move || rice_win::shell::open(&path).map_err(|error| BackendError::not_found(error.to_string()))).await
}
