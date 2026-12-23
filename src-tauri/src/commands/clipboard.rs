//! Clipboard history and screenshot commands (docs/BACKEND.md §4 "Zwischenablage").

use crate::clipboard;
use rice_core::BackendResult;
use rice_core::contract::{ClipEntry, IdArgs, Screenshot};
use tauri::AppHandle;

#[tauri::command]
pub async fn clipboard_list(app: AppHandle) -> BackendResult<Vec<ClipEntry>> {
    Ok(clipboard::list(&app))
}

#[tauri::command]
pub async fn clipboard_preview(app: AppHandle, args: IdArgs) -> BackendResult<Option<String>> {
    clipboard::preview(&app, args.id).await
}

#[tauri::command]
pub async fn clipboard_copy(app: AppHandle, args: IdArgs) -> BackendResult<()> {
    clipboard::copy(&app, args.id).await
}

#[tauri::command]
pub async fn clipboard_remove(app: AppHandle, args: IdArgs) -> BackendResult<()> {
    clipboard::remove(&app, &args.id)
}

#[tauri::command]
pub async fn clipboard_clear(app: AppHandle) -> BackendResult<()> {
    clipboard::forget(&app);
    Ok(())
}

#[tauri::command]
pub async fn clipboard_drag(app: AppHandle, args: IdArgs) -> BackendResult<()> {
    clipboard::drag(&app, &args.id)
}

#[tauri::command]
pub async fn screenshots_list(app: AppHandle) -> BackendResult<Vec<Screenshot>> {
    Ok(clipboard::screenshots(&app))
}

#[tauri::command]
pub async fn screenshots_preview(app: AppHandle, args: IdArgs) -> BackendResult<Option<String>> {
    clipboard::screenshot_preview(&app, args.id).await
}

#[tauri::command]
pub async fn screenshots_copy(app: AppHandle, args: IdArgs) -> BackendResult<()> {
    clipboard::screenshot_copy(&app, args.id).await
}

#[tauri::command]
pub async fn screenshots_open(app: AppHandle, args: IdArgs) -> BackendResult<()> {
    clipboard::screenshot_open(&app, args.id).await
}

#[tauri::command]
pub async fn screenshots_open_folder(app: AppHandle) -> BackendResult<()> {
    clipboard::open_folder(&app).await
}

#[tauri::command]
pub async fn screenshots_drag(app: AppHandle, args: IdArgs) -> BackendResult<()> {
    clipboard::screenshot_drag(&app, &args.id)
}
