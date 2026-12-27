//! Windows' own folder picker.

use crate::com::ComGuard;
use std::path::PathBuf;
use windows::Win32::System::Com::{CLSCTX_INPROC_SERVER, CoCreateInstance, CoTaskMemFree};
use windows::Win32::UI::Shell::{
    FOS_FORCEFILESYSTEM, FOS_NOCHANGEDIR, FOS_PATHMUSTEXIST, FOS_PICKFOLDERS, FileOpenDialog, IFileOpenDialog, SIGDN_FILESYSPATH,
};
use windows::core::HSTRING;

/// Lets the user pick one folder of the file system. `owner` (a raw HWND, 0 for
/// none) stays disabled while the picker is open. `None` when cancelled.
/// Blocks until the user decides; call it from a worker thread.
pub fn pick_folder(owner: isize, title: &str) -> Option<PathBuf> {
    let _com = ComGuard::sta();
    // SAFETY: COM is initialised for this thread; the returned path string is freed below.
    unsafe {
        let dialog: IFileOpenDialog = CoCreateInstance(&FileOpenDialog, None, CLSCTX_INPROC_SERVER).ok()?;
        let options = dialog.GetOptions().ok()?;
        dialog.SetOptions(options | FOS_PICKFOLDERS | FOS_FORCEFILESYSTEM | FOS_PATHMUSTEXIST | FOS_NOCHANGEDIR).ok()?;
        let _ = dialog.SetTitle(&HSTRING::from(title));
        let parent = (owner != 0).then(|| crate::window::hwnd(owner));
        // Cancelling returns an error (ERROR_CANCELLED), which ends here as None.
        dialog.Show(parent).ok()?;
        let item = dialog.GetResult().ok()?;
        let text = item.GetDisplayName(SIGDN_FILESYSPATH).ok()?;
        let path = text.to_string().ok();
        CoTaskMemFree(Some(text.0.cast()));
        path.map(PathBuf::from)
    }
}
