//! File search commands (docs/BACKEND.md, "Dateien nach Namen").

use crate::files;
use rice_core::BackendResult;
use rice_core::contract::{FileResult, PathArgs, QueryArgs};
use tauri::AppHandle;

#[tauri::command]
pub async fn files_search(app: AppHandle, args: QueryArgs) -> BackendResult<Vec<FileResult>> {
    files::search(&app, args.query).await
}

#[tauri::command]
pub async fn files_open(app: AppHandle, args: PathArgs) -> BackendResult<()> {
    files::open(&app, args.path).await
}
