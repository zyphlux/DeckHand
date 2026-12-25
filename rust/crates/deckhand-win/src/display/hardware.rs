use super::{Error, Result, check, color, percent_to_raw, wide};
use deckhand_core::model::{ColorState, DisplayItem};
use std::{
    thread,
    time::{Duration, Instant},
};
use windows::{
    Win32::{
        Devices::Display::*,
        Foundation::{GetLastError, HANDLE, LPARAM, RECT},
        Graphics::Gdi::*,
    },
    core::BOOL,
};

struct Physical(Vec<PHYSICAL_MONITOR>);
impl Drop for Physical {
    fn drop(&mut self) {
        unsafe {
            let _ = DestroyPhysicalMonitors(&self.0);
        }
    }
}

fn physical(monitor: HMONITOR) -> Option<Physical> {
    let mut count = 0;
    unsafe { GetNumberOfPhysicalMonitorsFromHMONITOR(monitor, &mut count) }.ok()?;
    if count == 0 {
        return None;
    }
    let mut monitors = vec![PHYSICAL_MONITOR::default(); count as usize];
    unsafe { GetPhysicalMonitorsFromHMONITOR(monitor, &mut monitors) }.ok()?;
    Some(Physical(monitors))
}

#[derive(Clone, Copy, Default)]
struct Level {
    min: u32,
    current: u32,
    max: u32,
}

fn level(handle: HANDLE, vcp: bool) -> Option<Level> {
    let mut l = Level::default();
    let ok = unsafe {
        if vcp {
            GetVCPFeatureAndVCPFeatureReply(handle, 0x10, None, &mut l.current, Some(&mut l.max))
        } else {
            GetMonitorBrightness(handle, &mut l.min, &mut l.current, &mut l.max)
        }
    };
    (ok != 0).then_some(l)
}

fn write(handle: HANDLE, vcp: bool, value: u32, deadline: Instant) -> Result<()> {
    check(deadline)?;
    let ok = unsafe {
        if vcp {
            SetVCPFeature(handle, 0x10, value)
        } else {
            SetMonitorBrightness(handle, value)
        }
    };
    if ok == 0 {
        return Err(Error::Windows(
            "亮度写入失败",
            unsafe { GetLastError() }.0 as i32,
        ));
    }
    let mut last = None;
    for _ in 0..4 {
        thread::sleep(Duration::from_millis(80));
        check(deadline)?;
        last = level(handle, vcp);
        if last.is_some_and(|l| l.current == value) {
            return Ok(());
        }
    }
    Err(Error::Device(if last.is_none() {
        "写入后无法回读"
    } else {
        "亮度回读与目标不一致，请刷新确认"
    }))
}

unsafe extern "system" fn collect(monitor: HMONITOR, _: HDC, _: *mut RECT, data: LPARAM) -> BOOL {
    // EnumDisplayMonitors calls synchronously with our live Vec.
    unsafe { (*(data.0 as *mut Vec<HMONITOR>)).push(monitor) };
    true.into()
}

pub(super) fn scan(request: Option<(&str, f64)>, deadline: Instant) -> Result<Vec<DisplayItem>> {
    let colors = color::read();
    if let Some((id, _)) = request
        && let Ok(map) = &colors
    {
        let mut matches = map
            .values()
            .filter(|t| t.state.device_path.as_deref() == Some(id));
        if matches.nth(1).is_some() {
            return Err(Error::Device("物理显示器映射不明确，硬件控制已禁用"));
        }
    }
    let mut monitors = Vec::<HMONITOR>::new();
    if !unsafe {
        EnumDisplayMonitors(
            None,
            None,
            Some(collect),
            LPARAM(std::ptr::from_mut(&mut monitors) as isize),
        )
    }
    .as_bool()
    {
        return Err(Error::Device("显示器枚举失败"));
    }
    let mut items = Vec::new();
    for monitor in monitors {
        check(deadline)?;
        let mut info = MONITORINFOEXW::default();
        info.monitorInfo.cbSize = size_of::<MONITORINFOEXW>() as u32;
        if !unsafe { GetMonitorInfoW(monitor, std::ptr::from_mut(&mut info).cast()) }.as_bool() {
            continue;
        }
        let work = info.monitorInfo.rcWork;
        let device = wide(&info.szDevice);
        let color = colors
            .as_ref()
            .ok()
            .and_then(|m| m.get(&device.to_ascii_uppercase()))
            .map(|t| t.state.clone())
            .unwrap_or_else(|| ColorState {
                error: Some(
                    colors
                        .as_ref()
                        .err()
                        .map_or_else(|| "未匹配到显示目标".into(), ToString::to_string),
                ),
                ..Default::default()
            });
        let base = DisplayItem {
            hdr_supported: color.hdr_supported.unwrap_or(false),
            id: color.device_path.clone().unwrap_or_else(|| device.clone()),
            name: color
                .friendly_name
                .clone()
                .filter(|s| !s.trim().is_empty())
                .unwrap_or_else(|| device.clone()),
            left: work.left,
            top: work.top,
            width: work.right - work.left,
            height: work.bottom - work.top,
            brightness_supported: false,
            minimum: 0,
            current: 0,
            maximum: 0,
            error: None,
            color,
        };
        if let Some((id, _)) = request
            && base.id != id
        {
            continue;
        }
        let Some(handles) = physical(monitor) else {
            items.push(DisplayItem {
                error: Some("无 DDC/CI 物理显示器接口".into()),
                ..base
            });
            continue;
        };
        // Never guess a physical target by index in a cloned or multi-handle setup.
        let writable = handles.0.len() == 1 && base.color.device_path.is_some();
        for (i, physical) in handles.0.iter().enumerate() {
            check(deadline)?;
            let handle = physical.hPhysicalMonitor;
            let mut item = base.clone();
            if !writable {
                item.id = format!("{device}:{i}");
                item.error = Some("物理显示器映射不明确，硬件控制已禁用".into());
            }
            let standard = level(handle, false);
            let vcp = standard.is_none();
            let l = standard.or_else(|| level(handle, true)).unwrap_or_default();
            item.minimum = l.min;
            item.maximum = l.max;
            item.current = l.current;
            item.brightness_supported =
                writable && l.max > l.min && (l.min..=l.max).contains(&l.current);
            if let Some((id, p)) = request {
                if !item.brightness_supported || item.id != id {
                    return Err(Error::Device("映射不明确、不支持或亮度超出范围"));
                }
                let raw = percent_to_raw(p, l.min, l.max)?;
                write(handle, vcp, raw, deadline)?;
                item.current = raw;
                return Ok(vec![item]);
            }
            items.push(item);
        }
    }
    Ok(items)
}
