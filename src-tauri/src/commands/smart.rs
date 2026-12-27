//! Smart search commands (docs/BACKEND.md, "Smarte Suche").

use crate::smart;
use rice_core::BackendResult;
use rice_core::contract::{PathArgs, QueryArgs, SmartAddFolderArgs, SmartFolder, SmartRemoveFolderArgs, SmartResult, SmartStatus};
use tauri::AppHandle;

#[tauri::command]
pub async fn smart_status(app: AppHandle) -> BackendResult<SmartStatus> {
    smart::status(&app).await
}

#[tauri::command]
pub async fn smart_search(app: AppHandle, args: QueryArgs) -> BackendResult<Vec<SmartResult>> {
    smart::search(&app, args.query).await
}

#[tauri::command]
pub async fn smart_open(app: AppHandle, args: PathArgs) -> BackendResult<()> {
    smart::open(&app, args.path).await
}

#[tauri::command]
pub async fn smart_thumbnail(app: AppHandle, args: PathArgs) -> BackendResult<Option<String>> {
    smart::thumbnail(&app, args.path).await
}

#[tauri::command]
pub async fn smart_add_folder(app: AppHandle, args: SmartAddFolderArgs) -> BackendResult<Option<SmartFolder>> {
    smart::add_folder(&app, args.kind, args.title).await
}

#[tauri::command]
pub async fn smart_remove_folder(app: AppHandle, args: SmartRemoveFolderArgs) -> BackendResult<()> {
    smart::remove_folder(&app, args.index, args.kind).await
}
