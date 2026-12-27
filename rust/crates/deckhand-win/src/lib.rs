//! Windows adapters (audio, displays, bluetooth, metrics, shortcuts) built on windows-rs.
pub mod adapter;
pub mod apps;
pub mod audio;
pub mod bluetooth;
pub mod comms_sync;
pub mod display;
pub mod metrics;
pub mod shortcuts;
pub mod update;

mod media;
mod power;

/// Use the display language, which can differ from regional formatting.
pub fn user_ui_language() -> String {
    use windows::Win32::Globalization::{GetUserDefaultUILanguage, LCIDToLocaleName};
    let mut name = [0u16; 85]; // LOCALE_NAME_MAX_LENGTH
    let len = unsafe { LCIDToLocaleName(GetUserDefaultUILanguage().into(), Some(&mut name), 0) };
    String::from_utf16_lossy(&name[..(len as usize).saturating_sub(1)])
}
