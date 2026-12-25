//! Read-only discovery of launchable apps, their icons, and native file pickers.
//!
//! Apps come from the shell "AppsFolder" (the Start menu's All apps list), which covers
//! desktop programs and packaged Store apps alike. Every target produced here is either a
//! `shell:AppsFolder\<id>` reference or a URL, so the host's launch allow-list applies.
use deckhand_core::{
    Error::{Device, Invalid},
    Result,
    command::launch_target,
};
use std::collections::HashSet;
use windows::{
    Win32::{
        Foundation::{ERROR_CANCELLED, HWND, SIZE},
        Graphics::Gdi::{
            BI_RGB, BITMAP, BITMAPINFO, BITMAPINFOHEADER, DIB_RGB_COLORS, DeleteObject, GetDC,
            GetDIBits, GetObjectW, HBITMAP, HGDIOBJ, ReleaseDC,
        },
        System::Com::{
            CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED, COINIT_DISABLE_OLE1DDE,
            CoCreateInstance, CoInitializeEx, CoTaskMemFree, CoUninitialize, IBindCtx,
        },
        UI::Shell::{
            BHID_EnumItems, FOLDERID_AppsFolder, FOS_FORCEFILESYSTEM, FOS_NODEREFERENCELINKS,
            FOS_PATHMUSTEXIST, FOS_PICKFOLDERS, FileOpenDialog, IEnumShellItems, IFileOpenDialog,
            IShellItem, IShellItemImageFactory, KF_FLAG_DEFAULT, SHCreateItemFromParsingName,
            SHGetKnownFolderItem, SIGDN, SIGDN_FILESYSPATH, SIGDN_NORMALDISPLAY,
            SIGDN_PARENTRELATIVEPARSING, SIIGBF_BIGGERSIZEOK, SIIGBF_ICONONLY,
        },
    },
    core::{HRESULT, HSTRING},
};

/// One entry of the Start menu's All apps list.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "PascalCase")]
pub struct InstalledApp {
    pub name: String,
    /// A validated launch target (`shell:AppsFolder\...` or a URL).
    pub target: String,
}

/// Shell objects need an STA; balance initialization on every exit path.
struct Apartment;
impl Apartment {
    fn enter() -> Result<Self> {
        unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED | COINIT_DISABLE_OLE1DDE) }
            .ok()
            .map_err(|_| Invalid("系统组件初始化失败"))?;
        Ok(Self)
    }
}
impl Drop for Apartment {
    fn drop(&mut self) {
        unsafe { CoUninitialize() }
    }
}

fn display_name(item: &IShellItem, kind: SIGDN) -> Option<String> {
    unsafe {
        let raw = item.GetDisplayName(kind).ok()?;
        let text = raw.to_string().ok();
        CoTaskMemFree(Some(raw.0 as _));
        text
    }
}

/// Uninstallers and help files clutter the list and are never what a tile should open.
fn is_noise(name: &str, id: &str) -> bool {
    let name = name.to_lowercase();
    let id = id.to_lowercase();
    name.contains("uninstall")
        || name.contains("卸载")
        || [".chm", ".txt", ".pdf", ".html", ".htm", ".ini", ".url"]
            .iter()
            .any(|ext| id.ends_with(ext))
}

/// Map a shell parsing name to a launch target, or None if the allow-list rejects it.
pub fn target_for(id: &str) -> Option<String> {
    let lower = id.to_ascii_lowercase();
    let target = if lower.starts_with("http://") || lower.starts_with("https://") {
        id.to_owned()
    } else {
        format!("shell:AppsFolder\\{id}")
    };
    launch_target(&target).then_some(target)
}

/// List every launchable entry in All apps. Read-only: nothing is started.
pub fn list() -> Result<Vec<InstalledApp>> {
    let _apartment = Apartment::enter()?;
    let fail = |_| Device("无法读取已安装的应用".into());
    unsafe {
        let folder: IShellItem =
            SHGetKnownFolderItem(&FOLDERID_AppsFolder, KF_FLAG_DEFAULT, None)
                .map_err(fail)?;
        let items: IEnumShellItems = folder
            .BindToHandler(None::<&IBindCtx>, &BHID_EnumItems)
            .map_err(fail)?;
        let mut seen = HashSet::new();
        let mut apps = Vec::new();
        loop {
            let mut slot = [None];
            let mut fetched = 0;
            if items.Next(&mut slot, Some(&mut fetched)).is_err() || fetched == 0 {
                break;
            }
            let Some(item) = slot[0].take() else { break };
            let (Some(name), Some(id)) = (
                display_name(&item, SIGDN_NORMALDISPLAY),
                display_name(&item, SIGDN_PARENTRELATIVEPARSING),
            ) else {
                continue;
            };
            let name = name.trim().to_owned();
            if name.is_empty() || is_noise(&name, &id) {
                continue;
            }
            if let Some(target) = target_for(&id)
                && seen.insert(target.to_lowercase())
            {
                apps.push(InstalledApp { name, target });
            }
        }
        apps.sort_by_key(|a| a.name.to_lowercase());
        Ok(apps)
    }
}

/// Render the shell icon of a launch target as straight-alpha RGBA rows.
fn icon_rgba(target: &str, size: i32) -> Result<(u32, u32, Vec<u8>)> {
    let _apartment = Apartment::enter()?;
    let fail = |_| Device("无法读取图标".into());
    unsafe {
        let factory: IShellItemImageFactory =
            SHCreateItemFromParsingName(&HSTRING::from(target), None::<&IBindCtx>).map_err(fail)?;
        let bitmap = factory
            .GetImage(
                SIZE { cx: size, cy: size },
                SIIGBF_ICONONLY | SIIGBF_BIGGERSIZEOK,
            )
            .map_err(fail)?;
        let pixels = read_bitmap(bitmap);
        let _ = DeleteObject(HGDIOBJ(bitmap.0));
        pixels
    }
}

unsafe fn read_bitmap(bitmap: HBITMAP) -> Result<(u32, u32, Vec<u8>)> {
    let bad = || Device("图标格式无效".into());
    unsafe {
        let mut info = BITMAP::default();
        if GetObjectW(
            HGDIOBJ(bitmap.0),
            size_of::<BITMAP>() as i32,
            Some(std::ptr::from_mut(&mut info).cast()),
        ) == 0
        {
            return Err(bad());
        }
        let (width, height) = (info.bmWidth, info.bmHeight.abs());
        if !(1..=512).contains(&width) || !(1..=512).contains(&height) {
            return Err(bad());
        }
        let mut header = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: width,
                biHeight: -height, // top-down rows
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB.0,
                ..Default::default()
            },
            ..Default::default()
        };
        let mut data = vec![0u8; (width * height * 4) as usize];
        let dc = GetDC(None);
        let rows = GetDIBits(
            dc,
            bitmap,
            0,
            height as u32,
            Some(data.as_mut_ptr().cast()),
            &mut header,
            DIB_RGB_COLORS,
        );
        ReleaseDC(None, dc);
        if rows != height {
            return Err(bad());
        }
        // Shell bitmaps are premultiplied BGRA; PNG wants straight RGBA.
        let no_alpha = data.as_chunks::<4>().0.iter().all(|p| p[3] == 0);
        for p in data.as_chunks_mut::<4>().0 {
            p.swap(0, 2);
            let a = p[3] as u32;
            if no_alpha {
                p[3] = 255; // icons without an alpha channel report alpha 0
            } else if a != 0 && a != 255 {
                for c in &mut p[..3] {
                    *c = ((*c as u32 * 255 + a / 2) / a).min(255) as u8;
                }
            }
        }
        Ok((width as u32, height as u32, data))
    }
}

/// PNG bytes of the shell icon for a launch target (app, file or folder).
pub fn icon_png(target: &str, size: i32) -> Result<Vec<u8>> {
    if !launch_target(target) || target.contains("://") {
        return Err(Invalid("图标目标无效"));
    }
    let (width, height, rgba) = icon_rgba(target, size.clamp(16, 256))?;
    let mut out = Vec::new();
    let mut encoder = png::Encoder::new(&mut out, width, height);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    encoder
        .write_header()
        .and_then(|mut w| w.write_image_data(&rgba))
        .map_err(|_| Device("图标编码失败".into()))?;
    Ok(out)
}

/// What the native picker should select.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pick {
    File,
    Folder,
}

/// Show the system open dialog. Returns None when the user cancels.
pub fn pick(kind: Pick, owner: Option<isize>, title: &str) -> Result<Option<String>> {
    let _apartment = Apartment::enter()?;
    let fail = |_| Device("无法打开选择窗口".into());
    unsafe {
        let dialog: IFileOpenDialog =
            CoCreateInstance(&FileOpenDialog, None, CLSCTX_INPROC_SERVER).map_err(fail)?;
        let mut options = dialog.GetOptions().map_err(fail)? | FOS_FORCEFILESYSTEM | FOS_PATHMUSTEXIST;
        options |= match kind {
            Pick::Folder => FOS_PICKFOLDERS,
            // Keep .lnk shortcuts as chosen instead of resolving them.
            Pick::File => FOS_NODEREFERENCELINKS,
        };
        dialog.SetOptions(options).map_err(fail)?;
        let _ = dialog.SetTitle(&HSTRING::from(title));
        let owner = owner.map(|h| HWND(h as _));
        if let Err(e) = dialog.Show(owner) {
            return if e.code() == HRESULT::from_win32(ERROR_CANCELLED.0) {
                Ok(None)
            } else {
                Err(Device("选择窗口异常关闭".into()))
            };
        }
        let item = dialog.GetResult().map_err(fail)?;
        let path = display_name(&item, SIGDN_FILESYSPATH).ok_or(Invalid("所选项目不是本地文件"))?;
        if launch_target(&path) {
            Ok(Some(path))
        } else {
            Err(Invalid("所选路径无法作为启动目标"))
        }
    }
}

/// A classic Windows tool, resolved against this machine's Windows directory.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "PascalCase")]
pub struct SystemTool {
    /// Stable key the UI uses to look up a localized name and glyph.
    pub key: &'static str,
    pub target: String,
}

/// Tools relative to the Windows directory. Control Panel applets (.cpl) and snap-ins
/// (.msc) open with their shell default verb, so no arguments are needed.
const SYSTEM_TOOLS: &[(&str, &str)] = &[
    ("control", r"System32\control.exe"),
    ("taskmgr", r"System32\Taskmgr.exe"),
    ("explorer", r"explorer.exe"),
    ("devmgmt", r"System32\devmgmt.msc"),
    ("diskmgmt", r"System32\diskmgmt.msc"),
    ("compmgmt", r"System32\compmgmt.msc"),
    ("services", r"System32\services.msc"),
    ("eventvwr", r"System32\eventvwr.msc"),
    ("taskschd", r"System32\taskschd.msc"),
    ("mmsys", r"System32\mmsys.cpl"),
    ("ncpa", r"System32\ncpa.cpl"),
    ("powercfg", r"System32\powercfg.cpl"),
    ("appwiz", r"System32\appwiz.cpl"),
    ("sysdm", r"System32\sysdm.cpl"),
    ("resmon", r"System32\resmon.exe"),
    ("msinfo32", r"System32\msinfo32.exe"),
    ("msconfig", r"System32\msconfig.exe"),
    ("cleanmgr", r"System32\cleanmgr.exe"),
    ("regedit", r"regedit.exe"),
    ("cmd", r"System32\cmd.exe"),
    ("powershell", r"System32\WindowsPowerShell\v1.0\powershell.exe"),
];

fn windows_dir() -> std::path::PathBuf {
    use windows::Win32::System::SystemInformation::GetWindowsDirectoryW;
    let mut buf = [0u16; 260];
    let len = unsafe { GetWindowsDirectoryW(Some(&mut buf)) } as usize;
    if (1..buf.len()).contains(&len) {
        String::from_utf16_lossy(&buf[..len]).into()
    } else {
        r"C:\Windows".into()
    }
}

/// Classic tools that exist on this machine, in catalog order. Read-only.
pub fn system_tools() -> Vec<SystemTool> {
    let root = windows_dir();
    SYSTEM_TOOLS
        .iter()
        .filter_map(|&(key, rel)| {
            let path = root.join(rel);
            let target = path.to_str()?.to_owned();
            (path.is_file() && launch_target(&target)).then_some(SystemTool { key, target })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn targets_respect_allow_list() {
        assert_eq!(
            target_for("Microsoft.WindowsCalculator_8wekyb3d8bbwe!App").as_deref(),
            Some(r"shell:AppsFolder\Microsoft.WindowsCalculator_8wekyb3d8bbwe!App")
        );
        assert_eq!(
            target_for("https://example.org/").as_deref(),
            Some("https://example.org/")
        );
        assert_eq!(target_for(r"..\evil"), None);
        assert_eq!(target_for("a|b"), None);
        assert!(is_noise("Uninstall Foo", "x"));
        assert!(is_noise("Foo 帮助", r"C:\foo\help.chm"));
        assert!(!is_noise("Visual Studio Code", "Microsoft.VisualStudioCode"));
    }

    /// Read-only: core tools resolve to existing files under the Windows directory.
    #[test]
    fn resolves_system_tools() {
        let tools = system_tools();
        for key in ["control", "taskmgr", "devmgmt", "cmd"] {
            assert!(tools.iter().any(|t| t.key == key), "missing {key}");
        }
        assert!(tools.iter().all(|t| launch_target(&t.target)));
    }

    /// Read-only probe of this machine's All apps list and one icon.
    #[test]
    fn lists_installed_apps() {
        let apps = list().expect("list apps");
        assert!(!apps.is_empty(), "All apps should not be empty");
        assert!(apps.iter().all(|a| launch_target(&a.target)));
        let first = apps.iter().find(|a| !a.target.contains("://")).expect("app");
        let png = icon_png(&first.target, 48).expect("icon");
        assert_eq!(&png[..4], b"\x89PNG");
    }
}
