use super::{Error, Result, check, nits_to_percent, wide};
use deckhand_core::model::ColorState;
use std::{
    collections::HashMap,
    ptr, thread,
    time::{Duration, Instant},
};
use windows::Win32::{
    Devices::Display::*,
    Foundation::{ERROR_INSUFFICIENT_BUFFER, LUID},
};

type Header = DISPLAYCONFIG_DEVICE_INFO_HEADER;
pub(super) struct Target {
    pub state: ColorState,
    adapter: LUID,
    id: u32,
}

// Request 15 (advanced color v2) is absent from these windows-rs bindings.
#[repr(C)]
#[derive(Default)]
struct Advanced {
    header: Header,
    flags: u32,
    encoding: u32,
    bits: u32,
    mode: u32,
}

// Private Windows request; interface facts per THIRD-PARTY-NOTICES.md (Twinkle Tray, set_maxtml).
#[repr(C)]
struct SetWhite {
    header: Header,
    value: u32,
    final_value: u8,
    reserved: [u8; 3],
}
fn header<T>(kind: DISPLAYCONFIG_DEVICE_INFO_TYPE, adapter: LUID, id: u32) -> Header {
    Header {
        r#type: kind,
        size: size_of::<T>() as u32,
        adapterId: adapter,
        id,
    }
}

fn paths() -> Result<Vec<DISPLAYCONFIG_PATH_INFO>> {
    let flags = QDC_ONLY_ACTIVE_PATHS;
    let (mut count, mut modes) = (0, 0);
    for _ in 0..3 {
        let err = unsafe { GetDisplayConfigBufferSizes(flags, &mut count, &mut modes) };
        if err.is_err() {
            return Err(Error::Windows("显示拓扑读取失败", err.0 as i32));
        }
        let mut paths = vec![DISPLAYCONFIG_PATH_INFO::default(); count as usize];
        let mut buffer = vec![DISPLAYCONFIG_MODE_INFO::default(); modes as usize];
        let err = unsafe {
            QueryDisplayConfig(
                flags,
                &mut count,
                paths.as_mut_ptr(),
                &mut modes,
                buffer.as_mut_ptr(),
                None,
            )
        };
        if err == ERROR_INSUFFICIENT_BUFFER {
            continue;
        }
        if err.is_err() {
            return Err(Error::Windows("显示拓扑读取失败", err.0 as i32));
        }
        paths.truncate(count as usize);
        return Ok(paths);
    }
    Err(Error::Device("显示拓扑正在变化，请刷新"))
}

fn target(adapter: LUID, id: u32) -> Target {
    let mut name = DISPLAYCONFIG_TARGET_DEVICE_NAME {
        header: header::<DISPLAYCONFIG_TARGET_DEVICE_NAME>(
            DISPLAYCONFIG_DEVICE_INFO_GET_TARGET_NAME,
            adapter,
            id,
        ),
        ..Default::default()
    };
    let mut advanced = Advanced {
        header: header::<Advanced>(DISPLAYCONFIG_DEVICE_INFO_TYPE(15), adapter, id),
        ..Default::default()
    };
    let mut white = DISPLAYCONFIG_SDR_WHITE_LEVEL {
        header: header::<DISPLAYCONFIG_SDR_WHITE_LEVEL>(
            DISPLAYCONFIG_DEVICE_INFO_GET_SDR_WHITE_LEVEL,
            adapter,
            id,
        ),
        ..Default::default()
    };
    // All packets start with a header specifying the full writable buffer size.
    let named = unsafe { DisplayConfigGetDeviceInfo(ptr::from_mut(&mut name).cast()) } == 0;
    let error = unsafe { DisplayConfigGetDeviceInfo(ptr::from_mut(&mut advanced).cast()) };
    let mode = match (error, advanced.mode) {
        (0, 0) => "SDR",
        (0, 1) => "WCG",
        (0, 2) => "HDR",
        _ => "Unknown",
    };
    let mut state = ColorState {
        mode: mode.into(),
        hdr_supported: (error == 0).then_some(advanced.flags & 16 != 0),
        error: (error != 0).then(|| format!("无法精确识别 HDR/WCG：{error}")),
        device_path: named
            .then(|| wide(&name.monitorDevicePath))
            .filter(|s| !s.is_empty()),
        friendly_name: named.then(|| wide(&name.monitorFriendlyDeviceName)),
        sdr_white_nits: None,
    };
    if mode == "HDR" {
        let error = unsafe { DisplayConfigGetDeviceInfo(ptr::from_mut(&mut white).cast()) };
        if error == 0 {
            state.sdr_white_nits = Some(white.SDRWhiteLevel as f64 * 80. / 1000.)
        } else {
            state.error = Some(format!("SDR 白电平读取失败：{error}"))
        }
    }
    Target { state, adapter, id }
}

pub(super) fn read() -> Result<HashMap<String, Target>> {
    let mut targets = HashMap::new();
    for path in paths()? {
        let s = path.sourceInfo;
        let mut source = DISPLAYCONFIG_SOURCE_DEVICE_NAME {
            header: header::<DISPLAYCONFIG_SOURCE_DEVICE_NAME>(
                DISPLAYCONFIG_DEVICE_INFO_GET_SOURCE_NAME,
                s.adapterId,
                s.id,
            ),
            ..Default::default()
        };
        if unsafe { DisplayConfigGetDeviceInfo(ptr::from_mut(&mut source).cast()) } != 0 {
            continue;
        }
        let key = wide(&source.viewGdiDeviceName).to_ascii_uppercase();
        let mut item = target(path.targetInfo.adapterId, path.targetInfo.id);
        if targets.contains_key(&key) {
            item.state = ColorState {
                error: Some("复制显示存在多个目标，暂不映射 SDR 白电平".into()),
                ..Default::default()
            };
        }
        targets.insert(key, item);
    }
    Ok(targets)
}

fn unique(path: &str) -> Result<Target> {
    let mut matches = read()?
        .into_values()
        .filter(|t| t.state.device_path.as_deref() == Some(path));
    match (matches.next(), matches.next()) {
        (Some(t), None) => Ok(t),
        _ => Err(Error::Device("目标 HDR 屏幕不可用或映射不明确，请刷新")),
    }
}

pub(super) fn set(path: &str, nits: f64, deadline: Instant) -> Result<f64> {
    let t = unique(path)?;
    if t.state.mode != "HDR" || t.state.sdr_white_nits.is_none() {
        return Err(Error::Device("HDR 状态已改变，无法设置 SDR 亮度"));
    }
    let request = SetWhite {
        header: header::<SetWhite>(DISPLAYCONFIG_DEVICE_INFO_TYPE(-18), t.adapter, t.id),
        value: (nits * 1000. / 80.) as u32,
        final_value: 1,
        reserved: [0; 3],
    };
    check(deadline)?;
    let error = unsafe { DisplayConfigSetDeviceInfo(ptr::from_ref(&request).cast()) };
    if error != 0 {
        return Err(Error::Windows("Windows 拒绝 SDR 白电平设置", error));
    }
    for _ in 0..4 {
        check(deadline)?;
        let actual = unique(path)?.state;
        if actual.mode != "HDR" {
            return Err(Error::Device("显示模式已改变，SDR 调整停止"));
        }
        if actual
            .sdr_white_nits
            .is_some_and(|v| (v - nits).abs() < 0.1)
        {
            return Ok(nits_to_percent(nits));
        }
        thread::sleep(Duration::from_millis(100));
    }
    Err(Error::Device("SDR 白电平写入后回读不一致，请刷新"))
}

pub(super) fn hdr(path: &str, enabled: bool, deadline: Instant) -> Result<()> {
    let t = unique(path)?;
    if t.state.hdr_supported != Some(true) {
        return Err(Error::Device("显示器不支持 HDR"));
    }
    let mut packet = DISPLAYCONFIG_SET_ADVANCED_COLOR_STATE {
        header: header::<DISPLAYCONFIG_SET_ADVANCED_COLOR_STATE>(
            DISPLAYCONFIG_DEVICE_INFO_SET_ADVANCED_COLOR_STATE,
            t.adapter,
            t.id,
        ),
        ..Default::default()
    };
    packet.Anonymous.value = u32::from(enabled);
    check(deadline)?;
    let code = unsafe { DisplayConfigSetDeviceInfo(ptr::from_ref(&packet).cast()) };
    if code != 0 {
        return Err(Error::Windows("无法切换 HDR", code));
    }
    Ok(())
}
