//! The clipboard: a listener thread that reads what was copied, writing an
//! entry back, the Screenshots folder, and dragging files out of rice.
//!
//! The listener owns a message-only window. Windows reports every change to it
//! (`WM_CLIPBOARDUPDATE`); bursts are coalesced with a timer, because apps
//! often put several formats on the clipboard one after another. The same
//! window owns what rice writes, so its own writes are recognised and skipped.

use crate::com::ComGuard;
use std::cell::RefCell;
use std::os::windows::ffi::OsStrExt;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::atomic::{AtomicIsize, Ordering};
use std::thread;
use std::time::Duration;
use windows::Win32::Foundation::{E_UNEXPECTED, GlobalFree, HANDLE, HGLOBAL, HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::System::Com::{CoTaskMemFree, IBindCtx, IDataObject};
use windows::Win32::System::DataExchange::{
    AddClipboardFormatListener, CloseClipboard, EmptyClipboard, GetClipboardData, GetClipboardOwner, IsClipboardFormatAvailable,
    OpenClipboard, RegisterClipboardFormatW, SetClipboardData,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Memory::{GMEM_MOVEABLE, GlobalAlloc, GlobalLock, GlobalSize, GlobalUnlock};
use windows::Win32::System::Ole::{CF_DIB, CF_HDROP, CF_UNICODETEXT, DROPEFFECT_COPY, IDropSource, OleInitialize, OleUninitialize};
use windows::Win32::UI::Shell::{
    BHID_DataObject, DROPFILES, DragQueryFileW, FOLDERID_Screenshots, HDROP, IShellItem, KF_FLAG_DEFAULT, SHCreateItemFromParsingName,
    SHDoDragDrop, SHGetKnownFolderPath,
};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DispatchMessageW, GetMessageW, HWND_MESSAGE, KillTimer, MSG, RegisterClassW, SetTimer,
    TranslateMessage, WINDOW_EX_STYLE, WINDOW_STYLE, WM_CLIPBOARDUPDATE, WM_TIMER, WNDCLASSW,
};
use windows::core::{HSTRING, PCWSTR, w};

/// What was copied, as the clipboard holds it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ClipData {
    Text(String),
    /// A PNG file's bytes (browsers, the Snipping Tool, Office).
    Png(Vec<u8>),
    /// A device-independent bitmap: a BMP file without its 14-byte header.
    Dib(Vec<u8>),
    Files(Vec<PathBuf>),
}

/// Window class of the listener; development builds use their own.
const CLASS: PCWSTR = if cfg!(debug_assertions) { w!("rice-clipboard-dev") } else { w!("rice-clipboard") };
const TIMER_READ: usize = 1;
/// Apps put their formats on the clipboard one by one; read once they are done.
const READ_DELAY_MS: u32 = 120;
/// Another app may hold the clipboard open for a moment.
const OPEN_ATTEMPTS: u32 = 10;
const OPEN_RETRY: Duration = Duration::from_millis(15);

/// The listener window (0 until it runs): owner of what rice writes.
static WINDOW: AtomicIsize = AtomicIsize::new(0);

struct State {
    handler: Rc<dyn Fn(ClipData)>,
}

thread_local! {
    static STATE: RefCell<Option<State>> = const { RefCell::new(None) };
}

/// Starts the listener thread. `handler` runs on it for everything copied
/// (except by rice itself and by apps that mark their content as private,
/// e.g. password managers); it may take a moment, later changes wait.
pub fn listen(handler: impl Fn(ClipData) + Send + 'static) -> std::io::Result<()> {
    thread::Builder::new().name("rice-clipboard".into()).spawn(move || {
        if let Err(error) = run(Rc::new(handler)) {
            log::error!("clipboard: {error}");
        }
    })?;
    Ok(())
}

fn run(handler: Rc<dyn Fn(ClipData)>) -> windows::core::Result<()> {
    let _com = ComGuard::sta();
    // SAFETY: standard window class registration and creation on this thread;
    // the window lives as long as the thread's message loop.
    let hwnd = unsafe {
        let instance = GetModuleHandleW(None)?;
        let wc = WNDCLASSW { lpfnWndProc: Some(window_proc), hInstance: instance.into(), lpszClassName: CLASS, ..Default::default() };
        if RegisterClassW(&wc) == 0 {
            return Err(windows::core::Error::from_thread());
        }
        CreateWindowExW(WINDOW_EX_STYLE(0), CLASS, w!("rice"), WINDOW_STYLE(0), 0, 0, 0, 0, Some(HWND_MESSAGE), None, Some(instance.into()), None)?
    };
    STATE.with(|s| *s.borrow_mut() = Some(State { handler }));
    WINDOW.store(hwnd.0 as isize, Ordering::SeqCst);
    // SAFETY: our own window; it lives as long as this thread.
    unsafe { AddClipboardFormatListener(hwnd)? };
    let mut msg = MSG::default();
    // SAFETY: standard message loop for the window created above.
    unsafe {
        while GetMessageW(&mut msg, None, 0, 0).as_bool() {
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
    Ok(())
}

unsafe extern "system" fn window_proc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    match msg {
        WM_CLIPBOARDUPDATE => {
            // SAFETY: timer on our own window; replaces a pending one with the same id.
            unsafe { SetTimer(Some(hwnd), TIMER_READ, READ_DELAY_MS, None) };
            LRESULT(0)
        }
        WM_TIMER if wparam.0 == TIMER_READ => {
            // SAFETY: our own timer.
            let _ = unsafe { KillTimer(Some(hwnd), TIMER_READ) };
            if let Some(data) = read(hwnd) {
                let handler = STATE.with(|s| s.borrow().as_ref().map(|s| Rc::clone(&s.handler)));
                if let Some(handler) = handler {
                    handler(data);
                }
            }
            LRESULT(0)
        }
        // SAFETY: default processing for everything else.
        _ => unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) },
    }
}

fn format(name: PCWSTR) -> u32 {
    // SAFETY: NUL-terminated name; the same name yields the same id everywhere.
    unsafe { RegisterClipboardFormatW(name) }
}

fn available(format: u32) -> bool {
    // SAFETY: plain query; works without opening the clipboard.
    unsafe { IsClipboardFormatAvailable(format).is_ok() }
}

/// Holds the clipboard open; closes it when dropped.
struct Open;

impl Open {
    fn new(owner: HWND) -> Option<Self> {
        for _ in 0..OPEN_ATTEMPTS {
            // SAFETY: plain call; closed in Drop.
            if unsafe { OpenClipboard(Some(owner)) }.is_ok() {
                return Some(Self);
            }
            thread::sleep(OPEN_RETRY);
        }
        None
    }
}

impl Drop for Open {
    fn drop(&mut self) {
        // SAFETY: balances the successful OpenClipboard of this guard.
        let _ = unsafe { CloseClipboard() };
    }
}

/// Copies a clipboard handle's memory. The clipboard must be open.
fn bytes(format: u32) -> Option<Vec<u8>> {
    // SAFETY: the clipboard is open; the memory is only read while locked.
    unsafe {
        let handle = GetClipboardData(format).ok()?;
        let memory = HGLOBAL(handle.0);
        let size = GlobalSize(memory);
        let data = GlobalLock(memory);
        if data.is_null() {
            return None;
        }
        let copy = std::slice::from_raw_parts(data.cast::<u8>(), size).to_vec();
        let _ = GlobalUnlock(memory);
        Some(copy)
    }
}

/// Whether the app that copied asks clipboard tools to look away (password
/// managers, Windows' own "don't keep in clipboard history").
fn is_private() -> bool {
    if available(format(w!("ExcludeClipboardContentFromMonitorProcessing"))) || available(format(w!("Clipboard Viewer Ignore"))) {
        return true;
    }
    // A DWORD; 0 means "keep out of the history".
    let history = format(w!("CanIncludeInClipboardHistory"));
    available(history) && bytes(history).is_some_and(|b| b.len() >= 4 && b[..4] == [0, 0, 0, 0])
}

fn read(owner: HWND) -> Option<ClipData> {
    // SAFETY: plain query.
    if unsafe { GetClipboardOwner() }.is_ok_and(|o| o == owner) {
        return None;
    }
    let _open = Open::new(owner)?;
    if is_private() {
        return None;
    }
    if available(u32::from(CF_HDROP.0)) {
        let files = files()?;
        return (!files.is_empty()).then_some(ClipData::Files(files));
    }
    if available(u32::from(CF_UNICODETEXT.0)) {
        let raw = bytes(u32::from(CF_UNICODETEXT.0))?;
        let wide: Vec<u16> = raw.as_chunks::<2>().0.iter().map(|c| u16::from_le_bytes(*c)).take_while(|&c| c != 0).collect();
        return Some(ClipData::Text(String::from_utf16_lossy(&wide)));
    }
    let png = format(w!("PNG"));
    if available(png) {
        return bytes(png).map(ClipData::Png);
    }
    if available(u32::from(CF_DIB.0)) {
        return bytes(u32::from(CF_DIB.0)).map(ClipData::Dib);
    }
    None
}

/// Paths of copied files. The clipboard must be open.
fn files() -> Option<Vec<PathBuf>> {
    // SAFETY: the clipboard is open; DragQueryFileW reads the HDROP without taking it.
    unsafe {
        let drop = HDROP(GetClipboardData(u32::from(CF_HDROP.0)).ok()?.0);
        let count = DragQueryFileW(drop, u32::MAX, None);
        let mut paths = Vec::new();
        for index in 0..count {
            let length = DragQueryFileW(drop, index, None);
            let mut buffer = vec![0u16; length as usize + 1];
            let written = DragQueryFileW(drop, index, Some(&mut buffer));
            paths.push(PathBuf::from(String::from_utf16_lossy(&buffer[..written as usize])));
        }
        Some(paths)
    }
}

/// What rice writes to the clipboard.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ClipWrite<'a> {
    Text(&'a str),
    /// An image: its PNG bytes and the same picture as a DIB (older apps).
    Image { png: &'a [u8], dib: &'a [u8] },
    Files(&'a [PathBuf]),
}

/// Puts something on the clipboard. Fails if the listener does not run or
/// another app holds the clipboard.
pub fn write(content: &ClipWrite<'_>) -> windows::core::Result<()> {
    let owner = HWND(WINDOW.load(Ordering::SeqCst) as *mut _);
    if owner.is_invalid() {
        return Err(windows::core::Error::from_hresult(E_UNEXPECTED));
    }
    let _open = Open::new(owner).ok_or_else(windows::core::Error::from_thread)?;
    // SAFETY: the clipboard is open with our window, which becomes its owner.
    unsafe { EmptyClipboard()? };
    match content {
        ClipWrite::Text(text) => {
            let wide: Vec<u16> = text.encode_utf16().chain([0]).collect();
            put(u32::from(CF_UNICODETEXT.0), &wide.iter().flat_map(|c| c.to_le_bytes()).collect::<Vec<_>>())
        }
        ClipWrite::Image { png, dib } => {
            put(format(w!("PNG")), png)?;
            put(u32::from(CF_DIB.0), dib)
        }
        ClipWrite::Files(paths) => {
            put(u32::from(CF_HDROP.0), &drop_files(paths))?;
            // Paste copies the files, it never moves them.
            put(format(w!("Preferred DropEffect")), &DROPEFFECT_COPY.0.to_le_bytes())
        }
    }
}

/// A `DROPFILES` block: the header, then the wide paths, each NUL-terminated,
/// and a final NUL.
fn drop_files(paths: &[PathBuf]) -> Vec<u8> {
    let header = DROPFILES { pFiles: size_of::<DROPFILES>() as u32, fWide: true.into(), ..Default::default() };
    // SAFETY: DROPFILES is plain data; viewing it as bytes is sound.
    let mut block = unsafe { std::slice::from_raw_parts((&raw const header).cast::<u8>(), size_of::<DROPFILES>()) }.to_vec();
    for path in paths {
        block.extend(path.as_os_str().encode_wide().chain([0]).flat_map(u16::to_le_bytes));
    }
    block.extend([0, 0]);
    block
}

/// Hands a copy of `data` to the open clipboard, which then owns it.
fn put(format: u32, data: &[u8]) -> windows::core::Result<()> {
    // SAFETY: fresh movable memory, filled while locked; the clipboard takes
    // it on success, otherwise it is freed here.
    unsafe {
        let memory = GlobalAlloc(GMEM_MOVEABLE, data.len().max(1))?;
        let target = GlobalLock(memory);
        if target.is_null() {
            let _ = GlobalFree(Some(memory));
            return Err(windows::core::Error::from_thread());
        }
        std::ptr::copy_nonoverlapping(data.as_ptr(), target.cast::<u8>(), data.len());
        let _ = GlobalUnlock(memory);
        if let Err(error) = SetClipboardData(format, Some(HANDLE(memory.0))) {
            let _ = GlobalFree(Some(memory));
            return Err(error);
        }
    }
    Ok(())
}

/// The Screenshots folder (Win+PrtScn and the Snipping Tool save there),
/// whether it exists yet or not.
pub fn screenshots_folder() -> Option<PathBuf> {
    // SAFETY: the returned string is freed below.
    unsafe {
        let path = SHGetKnownFolderPath(&FOLDERID_Screenshots, KF_FLAG_DEFAULT, None).ok()?;
        let result = path.to_string().ok().map(PathBuf::from);
        CoTaskMemFree(Some(path.0.cast()));
        result
    }
}

/// Starts dragging a file out of rice, the way Explorer does (with its
/// preview), and returns when it was dropped or cancelled. Must run on the UI
/// thread while the mouse button is still down; `window` is the window the
/// drag starts in.
pub fn drag_file(window: isize, path: &Path) -> windows::core::Result<()> {
    // SAFETY: OLE stays initialised for the drag; balanced below when this call did it.
    let ole = unsafe { OleInitialize(None) }.is_ok();
    // SAFETY: NUL-terminated path; the data object lives until the drag ends.
    let result = unsafe {
        SHCreateItemFromParsingName::<_, _, IShellItem>(&HSTRING::from(path.as_os_str()), None::<&IBindCtx>).and_then(|item| {
            let data: IDataObject = item.BindToHandler(None::<&IBindCtx>, &BHID_DataObject)?;
            SHDoDragDrop(Some(HWND(window as *mut _)), &data, None::<&IDropSource>, DROPEFFECT_COPY).map(|_| ())
        })
    };
    if ole {
        // SAFETY: balances the successful OleInitialize above.
        unsafe { OleUninitialize() };
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_a_drop_files_block() {
        let block = drop_files(&[PathBuf::from(r"C:\a.png"), PathBuf::from(r"D:\b")]);
        let header = size_of::<DROPFILES>();
        assert_eq!(u32::from_le_bytes(block[..4].try_into().unwrap()) as usize, header);
        let wide: Vec<u16> = block[header..].as_chunks::<2>().0.iter().map(|c| u16::from_le_bytes(*c)).collect();
        assert_eq!(String::from_utf16_lossy(&wide), "C:\\a.png\0D:\\b\0\0");
    }

    #[test]
    fn finds_the_screenshots_folder() {
        let folder = screenshots_folder().expect("known folder");
        assert!(folder.is_absolute());
    }
}
