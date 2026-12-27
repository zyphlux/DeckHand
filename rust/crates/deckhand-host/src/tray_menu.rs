//! The tray's popup menu: themed to match the app, crisp at any DPI, with
//! Fluent glyph icons like the Windows 11 shell menus.
use crate::wide;
use deckhand_core::ui_settings::UiSettings;
use std::{
    path::Path,
    ptr::{null, null_mut},
};
use windows_sys::Win32::{
    Foundation::*,
    Graphics::Gdi::*,
    System::{LibraryLoader::*, Registry::*},
    UI::{HiDpi::*, WindowsAndMessaging::*},
};

/// One row of the menu. `id == 0` is a separator.
pub struct Item {
    pub id: u32,
    pub label: String,
    pub glyph: char,
}

pub fn separator() -> Item {
    Item {
        id: 0,
        label: String::new(),
        glyph: '\0',
    }
}

/// The app theme decides the menu theme; "follow system" reads the apps setting.
pub fn is_dark(dir: &Path) -> bool {
    match UiSettings::load(dir).theme.as_deref() {
        Some("dark") => true,
        Some("light") => false,
        _ => system_dark(),
    }
}

fn system_dark() -> bool {
    let mut value = 1u32;
    let mut size = size_of::<u32>() as u32;
    let read = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            wide(r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize").as_ptr(),
            wide("AppsUseLightTheme").as_ptr(),
            RRF_RT_REG_DWORD,
            null_mut(),
            (&raw mut value).cast(),
            &mut size,
        )
    };
    read == ERROR_SUCCESS && value == 0
}

/// Win32 popup menus have no public dark mode. uxtheme's ordinals 135
/// (SetPreferredAppMode) and 136 (FlushMenuThemes) are what Explorer and
/// Notepad use; when they are missing the menu simply stays light.
fn apply_menu_theme(dark: bool) {
    unsafe {
        let uxtheme = LoadLibraryExW(
            wide("uxtheme.dll").as_ptr(),
            null_mut(),
            LOAD_LIBRARY_SEARCH_SYSTEM32,
        );
        if uxtheme.is_null() {
            return;
        }
        if let Some(set_mode) = GetProcAddress(uxtheme, 135 as _) {
            let set_mode: unsafe extern "system" fn(i32) -> i32 = std::mem::transmute(set_mode);
            // 2 = ForceDark, 3 = ForceLight.
            set_mode(if dark { 2 } else { 3 });
            if let Some(flush) = GetProcAddress(uxtheme, 136 as _) {
                let flush: unsafe extern "system" fn() = std::mem::transmute(flush);
                flush();
            }
        }
        // uxtheme stays loaded by user32 anyway; keep our reference balanced.
        FreeLibrary(uxtheme);
    }
}

/// Makes this thread's windows per-monitor DPI aware, so the menu renders
/// sharp instead of bitmap-stretched on scaled displays.
pub fn use_per_monitor_dpi() {
    unsafe {
        SetThreadDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
    }
}

fn dpi_at(point: POINT) -> u32 {
    let (mut x, mut y) = (96, 96);
    unsafe {
        let monitor = MonitorFromPoint(point, MONITOR_DEFAULTTONEAREST);
        if GetDpiForMonitor(monitor, MDT_EFFECTIVE_DPI, &mut x, &mut y) < 0 {
            return 96;
        }
    }
    x.max(96)
}

struct IconFont(HFONT);
impl IconFont {
    /// Segoe Fluent Icons ships with Windows 11; MDL2 has the same code points.
    fn load(dc: HDC, px: i32) -> Option<Self> {
        for face in ["Segoe Fluent Icons", "Segoe MDL2 Assets"] {
            let font = unsafe {
                CreateFontW(
                    -px,
                    0,
                    0,
                    0,
                    FW_NORMAL as _,
                    0,
                    0,
                    0,
                    DEFAULT_CHARSET as _,
                    OUT_DEFAULT_PRECIS as _,
                    CLIP_DEFAULT_PRECIS as _,
                    ANTIALIASED_QUALITY as _,
                    DEFAULT_PITCH as _,
                    wide(face).as_ptr(),
                )
            };
            if font.is_null() {
                continue;
            }
            // GDI silently substitutes missing faces; that would draw boxes.
            let mut actual = [0u16; 64];
            let len = unsafe {
                let old = SelectObject(dc, font);
                let len = GetTextFaceW(dc, actual.len() as i32, actual.as_mut_ptr());
                SelectObject(dc, old);
                len
            };
            let actual = String::from_utf16_lossy(&actual[..(len.max(1) as usize - 1)]);
            if actual.eq_ignore_ascii_case(face) {
                return Some(Self(font));
            }
            unsafe { DeleteObject(font) };
        }
        None
    }
}
impl Drop for IconFont {
    fn drop(&mut self) {
        unsafe { DeleteObject(self.0) };
    }
}

/// Turns a white-on-black coverage mask into premultiplied BGRA in `rgb`.
fn tint(pixels: &mut [u32], rgb: u32) {
    let [r, g, b] = [(rgb >> 16) & 0xFF, (rgb >> 8) & 0xFF, rgb & 0xFF];
    for px in pixels {
        let a = (*px >> 16 & 0xFF).max(*px >> 8 & 0xFF).max(*px & 0xFF);
        let scale = |c: u32| c * a / 255;
        *px = a << 24 | scale(r) << 16 | scale(g) << 8 | scale(b);
    }
}

/// Renders one glyph as a 32-bit premultiplied bitmap, the format themed
/// menus alpha-blend for `hbmpItem`.
fn glyph_bitmap(dc: HDC, font: &IconFont, glyph: char, size: i32, rgb: u32) -> HBITMAP {
    unsafe {
        let info = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: size,
                biHeight: -size,
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB,
                ..Default::default()
            },
            ..Default::default()
        };
        let mut bits = null_mut();
        let bitmap = CreateDIBSection(dc, &info, DIB_RGB_COLORS, &mut bits, null_mut(), 0);
        if bitmap.is_null() || bits.is_null() {
            return null_mut();
        }
        let old_bitmap = SelectObject(dc, bitmap);
        let old_font = SelectObject(dc, font.0);
        SetBkMode(dc, TRANSPARENT as _);
        SetTextColor(dc, 0x00FF_FFFF);
        let mut text: Vec<u16> = glyph.encode_utf16(&mut [0; 2]).to_vec();
        let mut rect = RECT {
            left: 0,
            top: 0,
            right: size,
            bottom: size,
        };
        DrawTextW(
            dc,
            text.as_mut_ptr(),
            text.len() as i32,
            &mut rect,
            DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX,
        );
        GdiFlush();
        SelectObject(dc, old_font);
        SelectObject(dc, old_bitmap);
        let pixels = std::slice::from_raw_parts_mut(bits.cast::<u32>(), (size * size) as usize);
        tint(pixels, rgb);
        bitmap
    }
}

/// Shows the menu at the cursor and returns the chosen id, or 0.
pub fn show(owner: HWND, items: &[Item], default_id: u32, dark: bool) -> u32 {
    unsafe {
        let menu = CreatePopupMenu();
        if menu.is_null() {
            return 0;
        }
        // One shared gutter for icons; no separate check-mark column.
        let style = MENUINFO {
            cbSize: size_of::<MENUINFO>() as u32,
            fMask: MIM_STYLE,
            dwStyle: MNS_CHECKORBMP,
            ..Default::default()
        };
        SetMenuInfo(menu, &style);

        let mut pos = POINT::default();
        GetCursorPos(&mut pos);
        let icon_px = (16 * dpi_at(pos) as i32 + 48) / 96;
        let dc = CreateCompatibleDC(null_mut());
        let font = if dc.is_null() {
            None
        } else {
            IconFont::load(dc, icon_px)
        };
        // Windows 11 menu text: near-white on dark, near-black on light.
        let ink = if dark { 0xFFFFFF } else { 0x1A1A1A };
        let mut bitmaps = Vec::new();
        for item in items {
            if item.id == 0 {
                AppendMenuW(menu, MF_SEPARATOR, 0, null());
                continue;
            }
            AppendMenuW(
                menu,
                MF_STRING,
                item.id as usize,
                wide(&item.label).as_ptr(),
            );
            if let Some(font) = &font {
                let bitmap = glyph_bitmap(dc, font, item.glyph, icon_px, ink);
                if !bitmap.is_null() {
                    let info = MENUITEMINFOW {
                        cbSize: size_of::<MENUITEMINFOW>() as u32,
                        fMask: MIIM_BITMAP,
                        hbmpItem: bitmap,
                        ..Default::default()
                    };
                    SetMenuItemInfoW(menu, item.id, FALSE, &info);
                    bitmaps.push(bitmap);
                }
            }
        }
        drop(font);
        if !dc.is_null() {
            DeleteDC(dc);
        }
        SetMenuDefaultItem(menu, default_id, FALSE as u32);
        apply_menu_theme(dark);

        SetForegroundWindow(owner);
        let choice = TrackPopupMenuEx(
            menu,
            TPM_RETURNCMD | TPM_RIGHTBUTTON | TPM_NONOTIFY,
            pos.x,
            pos.y,
            owner,
            null(),
        );
        PostMessageW(owner, WM_NULL, 0, 0);
        DestroyMenu(menu);
        // DestroyMenu leaves item bitmaps to their creator.
        for bitmap in bitmaps {
            DeleteObject(bitmap);
        }
        choice.max(0) as u32
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tint_premultiplies_coverage() {
        let mut px = [0x0000_0000, 0x00FF_FFFF, 0x0080_8080];
        tint(&mut px, 0xFFFFFF);
        assert_eq!(px, [0, 0xFFFF_FFFF, 0x8080_8080]);
        let mut px = [0x00FF_FFFF, 0x0080_8080];
        tint(&mut px, 0x1A1A1A);
        assert_eq!(px, [0xFF1A_1A1A, 0x800D_0D0D]);
    }

    #[test]
    fn glyph_renders_with_alpha() {
        unsafe {
            let dc = CreateCompatibleDC(null_mut());
            assert!(!dc.is_null());
            let font = IconFont::load(dc, 24).expect("Windows 11 ships an icon font");
            let bitmap = glyph_bitmap(dc, &font, '\u{E713}', 24, 0xFFFFFF);
            assert!(!bitmap.is_null());
            let mut info = BITMAPINFO {
                bmiHeader: BITMAPINFOHEADER {
                    biSize: size_of::<BITMAPINFOHEADER>() as u32,
                    biWidth: 24,
                    biHeight: -24,
                    biPlanes: 1,
                    biBitCount: 32,
                    biCompression: BI_RGB,
                    ..Default::default()
                },
                ..Default::default()
            };
            let mut px = [0u32; 24 * 24];
            GetDIBits(
                dc,
                bitmap,
                0,
                24,
                px.as_mut_ptr().cast(),
                &mut info,
                DIB_RGB_COLORS,
            );
            DeleteObject(bitmap);
            DeleteDC(dc);
            let opaque = px.iter().filter(|p| *p >> 24 == 0xFF).count();
            let clear = px.iter().filter(|p| **p == 0).count();
            assert!(opaque > 20 && clear > 200, "opaque {opaque}, clear {clear}");
            // Premultiplied: no channel exceeds alpha.
            assert!(px.iter().all(|p| (p & 0xFF) <= p >> 24));
        }
    }

    #[test]
    fn theme_follows_app_setting() {
        let temp = tempfile::tempdir().unwrap();
        let dir = temp.path();
        for (theme, dark) in [("dark", true), ("light", false)] {
            UiSettings {
                theme: Some(theme.into()),
                ..Default::default()
            }
            .save(dir)
            .unwrap();
            assert_eq!(is_dark(dir), dark);
        }
    }
}
