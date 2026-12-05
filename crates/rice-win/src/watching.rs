//! Is the user watching something? A full-screen app in front whose program
//! plays sound right now: a film, a video, a game (docs/BACKEND.md §4 "System").

use crate::occlusion::is_candidate;
use crate::window::{class_name, foreground, hwnd, raw, window_rect};
use rice_core::geometry::PhysRect;
use std::path::{Path, PathBuf};
use windows::Win32::Graphics::Gdi::{GetMonitorInfoW, MONITOR_DEFAULTTONULL, MONITORINFO, MonitorFromWindow};
use windows::Win32::Media::Audio::{
    AudioSessionStateActive, DEVICE_STATE_ACTIVE, IAudioSessionControl2, IAudioSessionManager2, IMMDeviceEnumerator,
    MMDeviceEnumerator, eRender,
};
use windows::Win32::System::Com::{CLSCTX_ALL, CoCreateInstance};
use windows::Win32::System::Threading::GetCurrentProcessId;
use windows::Win32::UI::Shell::{QUNS_RUNNING_D3D_FULL_SCREEN, SHQueryUserNotificationState};
use windows::Win32::UI::WindowsAndMessaging::{
    FindWindowExW, GWL_STYLE, GetWindowLongPtrW, GetWindowThreadProcessId, IsZoomed, WS_CAPTION,
};
use windows::core::{Interface, PCWSTR, w};

/// Looks for a full-screen app that plays sound. Create and use it on one
/// thread that initialised COM (Core Audio objects are not thread-safe in windows-rs).
pub struct Watching {
    devices: IMMDeviceEnumerator,
}

impl Watching {
    /// Needs COM on the calling thread (see [`crate::com::ComGuard`]).
    pub fn new() -> windows::core::Result<Self> {
        // SAFETY: plain COM creation on a thread with COM initialised.
        let devices = unsafe { CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)? };
        Ok(Self { devices })
    }

    /// The program of the full-screen app in front, if it plays sound right now.
    pub fn fullscreen_player(&self) -> Option<PathBuf> {
        let program = crate::processes::exe_path(fullscreen_process()?)?;
        // Browsers play sound from a helper process of the same program.
        let mut sounding = self.sounding_processes().into_iter().filter_map(crate::processes::exe_path);
        sounding.any(|path| same_path(&path, &program)).then_some(program)
    }

    /// Processes with a running output stream on any output device.
    fn sounding_processes(&self) -> Vec<u32> {
        let mut pids = Vec::new();
        // SAFETY: COM calls on the thread that created the enumerator; devices
        // and sessions may vanish meanwhile, so every error just skips one.
        unsafe {
            let Ok(devices) = self.devices.EnumAudioEndpoints(eRender, DEVICE_STATE_ACTIVE) else {
                return pids;
            };
            for index in 0..devices.GetCount().unwrap_or(0) {
                let Ok(device) = devices.Item(index) else { continue };
                let Ok(manager) = device.Activate::<IAudioSessionManager2>(CLSCTX_ALL, None) else { continue };
                let Ok(sessions) = manager.GetSessionEnumerator() else { continue };
                for number in 0..sessions.GetCount().unwrap_or(0) {
                    let Some(session) = sessions.GetSession(number).ok().and_then(|s| s.cast::<IAudioSessionControl2>().ok())
                    else {
                        continue;
                    };
                    if session.GetState().is_ok_and(|state| state == AudioSessionStateActive)
                        && let Ok(pid) = session.GetProcessId()
                        && pid != 0
                    {
                        pids.push(pid);
                    }
                }
            }
        }
        pids.sort_unstable();
        pids.dedup();
        pids
    }
}

/// The process behind the foreground window if that window fills its monitor.
fn fullscreen_process() -> Option<u32> {
    // SAFETY: no arguments.
    let own_pid = unsafe { GetCurrentProcessId() };
    let front = foreground();
    if front == 0 || !is_candidate(front, own_pid) {
        return None;
    }
    // SAFETY: no arguments.
    let exclusive = unsafe { SHQueryUserNotificationState() }.ok() == Some(QUNS_RUNNING_D3D_FULL_SCREEN);
    if !exclusive && !fills_monitor(front) {
        return None;
    }
    // Store apps: the frame belongs to ApplicationFrameHost, the content to the app.
    let content = if class_name(front) == "ApplicationFrameWindow" {
        // SAFETY: Windows validates the handle; NUL-terminated class name.
        unsafe { FindWindowExW(Some(hwnd(front)), None, w!("Windows.UI.Core.CoreWindow"), PCWSTR::null()) }
            .map_or(front, raw)
    } else {
        front
    };
    let mut pid = 0u32;
    // SAFETY: read-only query into a local.
    unsafe { GetWindowThreadProcessId(hwnd(content), Some(&mut pid)) };
    (pid != 0).then_some(pid)
}

/// Covers the whole monitor and is not merely maximised: with a self-hiding
/// taskbar a maximised window covers it too, but full-screen modes drop the
/// title bar or leave the maximised state.
fn fills_monitor(window: isize) -> bool {
    let handle = hwnd(window);
    // SAFETY: Windows validates the handle; MONITORINFO is sized correctly.
    unsafe {
        let monitor = MonitorFromWindow(handle, MONITOR_DEFAULTTONULL);
        if monitor.is_invalid() {
            return false;
        }
        let mut info = MONITORINFO { cbSize: std::mem::size_of::<MONITORINFO>() as u32, ..Default::default() };
        if !GetMonitorInfoW(monitor, &mut info).as_bool() {
            return false;
        }
        let r = info.rcMonitor;
        let screen = PhysRect::from_edges(r.left, r.top, r.right, r.bottom);
        if !window_rect(window).is_some_and(|w| w.contains_rect(&screen)) {
            return false;
        }
        let style = GetWindowLongPtrW(handle, GWL_STYLE) as u32;
        !IsZoomed(handle).as_bool() || style & WS_CAPTION.0 != WS_CAPTION.0
    }
}

fn same_path(a: &Path, b: &Path) -> bool {
    a.as_os_str().eq_ignore_ascii_case(b.as_os_str())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::com::ComGuard;

    /// `cargo test -p rice-win prints_the_full_screen_player -- --ignored --nocapture`
    /// (read-only): which programs play sound and whether one is in full screen.
    #[test]
    #[ignore = "diagnostic: depends on what runs on this machine"]
    fn prints_the_full_screen_player() {
        let _com = ComGuard::mta();
        let watching = Watching::new().unwrap();
        for pid in watching.sounding_processes() {
            println!("sound: pid {pid} {:?}", crate::processes::exe_path(pid));
        }
        println!("full-screen process: {:?}", fullscreen_process());
        println!("player: {:?}", watching.fullscreen_player());
    }
}
