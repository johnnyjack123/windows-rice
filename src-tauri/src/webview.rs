//! Settings shared by every webview window.

/// Browser arguments of every webview. All windows share one WebView2
/// browser process, which only works with identical arguments, so every
/// builder must use this constant: wry's defaults plus autoplay without a
/// user gesture (alarm and pomodoro sounds).
pub const BROWSER_ARGS: &str =
    "--disable-features=msWebOOUI,msPdfOOUI,msSmartScreenProtection --autoplay-policy=no-user-gesture-required";

/// Window title (the app name; not shown for the island or break windows).
pub const TITLE: &str = "rice";

/// Asks WebView2 to keep a window's memory small (`low`) or to work normally
/// again. While low, WebView2 drops caches, collects garbage and lets Windows
/// page out what the page does not touch; scripts keep running, and memory
/// that is used again comes back on demand. Best effort: failures are logged.
pub fn set_memory_low(window: &tauri::WebviewWindow, low: bool) {
    let scheduled = window.with_webview(move |webview| {
        use webview2_com::Microsoft::Web::WebView2::Win32::{
            COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_LOW, COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_NORMAL, ICoreWebView2_19,
        };
        use windows_core::Interface;
        let level = if low { COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_LOW } else { COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_NORMAL };
        // SAFETY: COM calls on the webview's own UI thread (with_webview runs
        // there); the controller outlives this closure.
        let result = unsafe {
            webview
                .controller()
                .CoreWebView2()
                .and_then(|core| core.cast::<ICoreWebView2_19>())
                .and_then(|core| core.SetMemoryUsageTargetLevel(level))
        };
        if let Err(error) = result {
            log::info!("webview: memory level not changed ({error})");
        }
    });
    if let Err(error) = scheduled {
        log::info!("webview: memory level not changed ({error})");
    }
}
