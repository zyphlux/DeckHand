//! Windows Core Audio. All COM objects stay in the apartment that created them.
mod policy;
pub(crate) mod sessions;
mod watch;
pub use watch::{Event, Subscription, watch, watch_with_volume};

use deckhand_core::model::{AudioItem, AudioSnapshot};
use windows::Win32::{
    Devices::FunctionDiscovery::PKEY_Device_FriendlyName,
    Foundation::RPC_E_CHANGED_MODE,
    Media::Audio::{Endpoints::IAudioEndpointVolume, *},
    System::{Com::*, Variant::VT_LPWSTR},
};
use windows_core::GUID;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Flow {
    Output,
    Input,
}
impl Flow {
    fn native(self) -> EDataFlow {
        match self {
            Self::Output => eRender,
            Self::Input => eCapture,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Role {
    Console,
    Multimedia,
    Communications,
}
impl Role {
    fn native(self) -> ERole {
        match self {
            Self::Console => eConsole,
            Self::Multimedia => eMultimedia,
            Self::Communications => eCommunications,
        }
    }
}

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("找不到该应用的音频会话")]
    NoSession,
    #[error("只读模式已阻止设备写入")]
    ReadOnly,
    #[error("音频设备操作失败（{code:?}）", code = .0.code())]
    Windows(#[from] windows_core::Error),
    #[error("设备已离线")]
    Offline,
    #[error("音量必须在 0 到 1 之间")]
    InvalidVolume,
    #[error("音量回读未确认")]
    Volume,
    #[error("静音状态回读未确认")]
    Mute,
    #[error("默认设备回读未确认")]
    DefaultDevice,
    #[error("无法启动音频工作线程")]
    Thread(#[from] std::io::Error),
    #[error("音频工作线程已停止")]
    Stopped,
}

type Result<T> = std::result::Result<T, Error>;

struct Apartment;
impl Drop for Apartment {
    fn drop(&mut self) {
        unsafe { CoUninitialize() }
    }
}

fn mta<T: Send>(work: impl FnOnce() -> Result<T> + Send) -> Result<T> {
    let hr = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) };
    if hr == RPC_E_CHANGED_MODE {
        // An STA caller cannot switch apartment models in place.
        return std::thread::scope(|scope| {
            std::thread::Builder::new()
                .spawn_scoped(scope, || {
                    unsafe { CoInitializeEx(None, COINIT_MULTITHREADED).ok()? };
                    let _guard = Apartment;
                    work()
                })?
                .join()
                .map_err(|_| Error::Stopped)?
        });
    }
    hr.ok()?;
    let _guard = Apartment;
    work()
}

fn enumerator() -> Result<IMMDeviceEnumerator> {
    Ok(unsafe { CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)? })
}

fn device_id(device: &IMMDevice) -> Result<String> {
    unsafe {
        let id = device.GetId()?;
        let value = String::from_utf16_lossy(id.as_wide());
        CoTaskMemFree(Some(id.0.cast()));
        Ok(value)
    }
}

fn friendly_name(device: &IMMDevice) -> Option<String> {
    unsafe {
        let props = device.OpenPropertyStore(STGM_READ).ok()?;
        let value = props.GetValue(&PKEY_Device_FriendlyName).ok()?;
        // PROPVARIANT owns the string and clears it on drop.
        if value.vt() != VT_LPWSTR {
            return None;
        }
        let ptr = value.Anonymous.Anonymous.Anonymous.pwszVal;
        (!ptr.is_null()).then(|| String::from_utf16_lossy(ptr.as_wide()))
    }
}

/// Look up a role independently. Missing defaults and COM failures yield None.
pub fn default_id(flow: Flow, role: Role) -> Option<String> {
    mta(|| {
        device_id(&unsafe { enumerator()?.GetDefaultAudioEndpoint(flow.native(), role.native())? })
    })
    .ok()
}

fn volume(device: &IMMDevice) -> Result<IAudioEndpointVolume> {
    Ok(unsafe { device.Activate(CLSCTX_ALL, None)? })
}

/// List active endpoints and the multimedia master's scalar volume and mute.
/// Preserve devices already enumerated if a later operation fails.
pub fn read(flow: Flow) -> AudioSnapshot {
    let mut devices = Vec::new();
    let result = mta(|| unsafe {
        let en = enumerator()?;
        let current = en.GetDefaultAudioEndpoint(flow.native(), eMultimedia).ok();
        let default = current.as_ref().map(device_id).transpose()?;
        let list = en.EnumAudioEndpoints(flow.native(), DEVICE_STATE_ACTIVE)?;
        for index in 0..list.GetCount()? {
            let device = list.Item(index)?;
            let id = device_id(&device)?;
            devices.push(AudioItem {
                is_default: default.as_ref() == Some(&id),
                name: friendly_name(&device).unwrap_or_else(|| id.clone()),
                id,
            });
        }
        let Some(device) = current else {
            return Ok((0., false));
        };
        let master = volume(&device)?;
        Ok((
            master.GetMasterVolumeLevelScalar()?,
            master.GetMute()?.as_bool(),
        ))
    });
    match result {
        Ok((volume, muted)) => AudioSnapshot {
            devices,
            volume,
            muted,
            error: None,
        },
        Err(e) => AudioSnapshot {
            devices,
            volume: 0.,
            muted: false,
            error: Some(e.to_string()),
        },
    }
}

fn change_master(
    flow: Flow,
    change: impl FnOnce(IAudioEndpointVolume) -> windows_core::Result<()> + Send,
) -> Result<AudioSnapshot> {
    mta(|| {
        let device = unsafe { enumerator()?.GetDefaultAudioEndpoint(flow.native(), eMultimedia)? };
        change(volume(&device)?)?;
        Ok(read(flow))
    })
}

/// Set the multimedia master's scalar volume and verify within one percent.
pub fn set_volume(flow: Flow, value: f32) -> Result<()> {
    if !(0.0..=1.0).contains(&value) {
        return Err(Error::InvalidVolume);
    }
    let snapshot = change_master(flow, |v| unsafe {
        v.SetMasterVolumeLevelScalar(value, &GUID::zeroed())
    })?;
    verify_volume(&snapshot, value)
}

fn verify_volume(snapshot: &AudioSnapshot, value: f32) -> Result<()> {
    if snapshot.error.is_none() && (snapshot.volume - value).abs() <= 0.01 {
        Ok(())
    } else {
        Err(Error::Volume)
    }
}

/// Set and verify the multimedia master's mute state.
pub fn set_mute(flow: Flow, muted: bool) -> Result<()> {
    let snapshot = change_master(flow, |v| unsafe { v.SetMute(muted, &GUID::zeroed()) })?;
    verify_mute(&snapshot, muted)
}

fn verify_mute(snapshot: &AudioSnapshot, muted: bool) -> Result<()> {
    if snapshot.error.is_none() && snapshot.muted == muted {
        Ok(())
    } else {
        Err(Error::Mute)
    }
}

/// Switch console and multimedia only, then verify the multimedia default.
pub fn set_default(flow: Flow, id: &str) -> Result<()> {
    mta(|| {
        if !read(flow).devices.iter().any(|d| d.id == id) {
            return Err(Error::Offline);
        }
        policy::set(id, &[Role::Console, Role::Multimedia])?;
        if !read(flow)
            .devices
            .iter()
            .any(|d| d.id == id && d.is_default)
        {
            return Err(Error::DefaultDevice);
        }
        Ok(())
    })
}

/// Switch only the communications role for the endpoint's flow.
pub fn set_communications(id: &str) -> Result<()> {
    mta(|| policy::set(id, &[Role::Communications]))
}

#[cfg(test)]
mod tests {
    use super::*;
    use windows_core::Interface;

    #[test]
    fn readback_requires_success_and_matching_values() {
        let mut snapshot = AudioSnapshot {
            devices: vec![],
            volume: 0.5,
            muted: true,
            error: None,
        };
        assert!(verify_volume(&snapshot, 0.509).is_ok());
        assert!(verify_mute(&snapshot, true).is_ok());
        assert!(matches!(
            verify_volume(&snapshot, 0.489),
            Err(Error::Volume)
        ));
        assert!(matches!(verify_mute(&snapshot, false), Err(Error::Mute)));
        snapshot.error = Some("设备已离线".into());
        assert!(verify_volume(&snapshot, 0.5).is_err());
        assert!(verify_mute(&snapshot, true).is_err());
    }

    #[test]
    fn core_audio_contract() {
        assert_eq!(
            IAudioEndpointVolume::IID,
            GUID::from_u128(0x5cdf2c82_841e_4546_9722_0cf74078229a)
        );
        assert_eq!(PKEY_Device_FriendlyName.pid, 14);
        assert_eq!(
            PKEY_Device_FriendlyName.fmtid,
            GUID::from_u128(0xa45c254e_df1c_4efd_8020_67d146a850e0)
        );
        assert_eq!(
            [Role::Console, Role::Multimedia, Role::Communications].map(|r| r.native().0),
            [0, 1, 2]
        );
    }
}
