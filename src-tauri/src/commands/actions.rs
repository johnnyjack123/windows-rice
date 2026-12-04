//! Actions other programs trigger (docs/AUTOMATION.md).

use crate::actions;
use rice_core::BackendResult;
use rice_core::contract::ActionDoneArgs;
use tauri::AppHandle;

#[tauri::command]
pub async fn actions_done(app: AppHandle, args: ActionDoneArgs) -> BackendResult<()> {
    actions::done(&app, &args.id, args.outcome);
    Ok(())
}
