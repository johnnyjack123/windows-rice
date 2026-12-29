//! Thin, Tauri-independent wrappers around the Windows APIs the backend needs.
//!
//! Each function does one Windows thing and returns plain Rust data; policy
//! (what to emit when) lives in the app crate.

#![cfg(windows)]

pub mod appearance;
pub mod apps;
pub mod audio;
pub mod autostart;
pub mod banners;
pub mod bluetooth;
pub mod clipboard;
pub mod brightness;
pub mod com;
pub mod console;
pub mod credentials;
pub mod dialog;
pub mod emberwick;
pub mod events;
pub mod fonts;
pub mod locale;
pub mod media;
pub mod monitors;
pub mod notifications;
pub mod occlusion;
pub mod pipes;
pub mod power;
pub mod processes;
pub mod radios;
mod registry;
pub mod shell;
pub mod sysmon;
pub mod wallpaper;
pub mod watching;
pub mod wifi;
pub mod window;
pub mod winsearch;

/// Converts a NUL-terminated UTF-16 buffer to a `String`.
pub(crate) fn from_wide(buffer: &[u16]) -> String {
    let len = buffer.iter().position(|&c| c == 0).unwrap_or(buffer.len());
    String::from_utf16_lossy(&buffer[..len])
}

/// Formats a COLORREF (`0x00BBGGRR`) as "#rrggbb".
pub fn colorref_to_hex(value: u32) -> String {
    let r = value & 0xff;
    let g = (value >> 8) & 0xff;
    let b = (value >> 16) & 0xff;
    format!("#{r:02x}{g:02x}{b:02x}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn converts_colorrefs() {
        assert_eq!(colorref_to_hex(0x00d4_7800), "#0078d4");
        assert_eq!(colorref_to_hex(0), "#000000");
    }

    #[test]
    fn reads_wide_strings() {
        let wide: Vec<u16> = "DISPLAY1\0garbage".encode_utf16().collect();
        assert_eq!(from_wide(&wide), "DISPLAY1");
        assert_eq!(from_wide(&[]), "");
    }
}
