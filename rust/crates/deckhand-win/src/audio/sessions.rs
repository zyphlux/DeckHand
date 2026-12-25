use super::{Event, Result, enumerator, mta};
use deckhand_core::model::AppSession;
use std::{collections::BTreeMap, sync::mpsc::Sender};
use windows::Win32::{
    Foundation::CloseHandle,
    Media::Audio::*,
    System::{Com::CLSCTX_ALL, Threading::*},
};
use windows_core::{BOOL, GUID, Interface, PCWSTR, PWSTR, Ref, implement};

fn manager() -> Result<IAudioSessionManager2> {
    unsafe {
        Ok(enumerator()?
            .GetDefaultAudioEndpoint(eRender, eMultimedia)?
            .Activate(CLSCTX_ALL, None)?)
    }
}
fn controls(manager: &IAudioSessionManager2) -> Result<Vec<IAudioSessionControl>> {
    unsafe {
        let list = manager.GetSessionEnumerator()?;
        Ok((0..list.GetCount()?)
            .filter_map(|i| list.GetSession(i).ok())
            .collect())
    }
}
fn active() -> Result<BTreeMap<u32, Vec<ISimpleAudioVolume>>> {
    let mut groups = BTreeMap::new();
    for c in controls(&manager()?)? {
        unsafe {
            if c.GetState().ok() != Some(AudioSessionStateActive) {
                continue;
            }
            if let (Ok(pid), Ok(vol)) = (
                c.cast::<IAudioSessionControl2>()
                    .and_then(|s| s.GetProcessId()),
                c.cast::<ISimpleAudioVolume>(),
            ) {
                groups.entry(pid).or_insert_with(Vec::new).push(vol)
            }
        }
    }
    Ok(groups)
}
fn image(pid: u32) -> Option<String> {
    unsafe {
        let process = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()?;
        let mut path = vec![0u16; 32768];
        let mut len = path.len() as u32;
        let result = QueryFullProcessImageNameW(
            process,
            PROCESS_NAME_WIN32,
            PWSTR(path.as_mut_ptr()),
            &mut len,
        );
        let _ = CloseHandle(process);
        result.ok()?;
        Some(
            String::from_utf16_lossy(&path[..len as usize])
                .rsplit('\\')
                .next()?
                .into(),
        )
    }
}
pub(crate) fn read() -> Result<Vec<AppSession>> {
    mta(|| {
        Ok(active()?
            .into_iter()
            .filter_map(|(pid, volumes)| {
                let process_name = image(pid).unwrap_or_else(|| {
                    if pid == 0 {
                        "系统声音".into()
                    } else {
                        format!("进程 {pid}")
                    }
                });
                let name = std::path::Path::new(&process_name)
                    .file_stem()?
                    .to_string_lossy()
                    .into_owned();
                let volume = volumes.first()?;
                Some(AppSession {
                    id: pid.to_string(),
                    name,
                    process_name,
                    volume: unsafe { volume.GetMasterVolume().ok()? } * 100.,
                    muted: unsafe { volume.GetMute().ok()? }.as_bool(),
                })
            })
            .collect())
    })
}
pub(crate) fn set(id: &str, value: f64, mute: bool) -> Result<()> {
    mta(|| {
        let groups = active()?;
        let volumes = id
            .parse::<u32>()
            .ok()
            .and_then(|pid| groups.get(&pid))
            .ok_or(super::Error::NoSession)?;
        for v in volumes {
            unsafe {
                if mute {
                    v.SetMute(value == 1., std::ptr::null())?
                } else {
                    v.SetMasterVolume(value as f32 / 100., std::ptr::null())?
                }
            }
        }
        Ok(())
    })
}
type Tx = Sender<Option<Event>>;
#[implement(IAudioSessionNotification, IAudioSessionEvents)]
struct Events(Tx);
impl Events_Impl {
    fn notify(&self, event: Event) -> windows_core::Result<()> {
        let _ = self.0.send(Some(event));
        Ok(())
    }
}
impl IAudioSessionNotification_Impl for Events_Impl {
    fn OnSessionCreated(&self, _: Ref<IAudioSessionControl>) -> windows_core::Result<()> {
        self.notify(Event::SessionsChanged)
    }
}
impl IAudioSessionEvents_Impl for Events_Impl {
    fn OnDisplayNameChanged(&self, _: &PCWSTR, _: *const GUID) -> windows_core::Result<()> {
        Ok(())
    }
    fn OnIconPathChanged(&self, _: &PCWSTR, _: *const GUID) -> windows_core::Result<()> {
        Ok(())
    }
    fn OnSimpleVolumeChanged(&self, _: f32, _: BOOL, _: *const GUID) -> windows_core::Result<()> {
        self.notify(Event::VolumeChanged)
    }
    fn OnChannelVolumeChanged(
        &self,
        _: u32,
        _: *const f32,
        _: u32,
        _: *const GUID,
    ) -> windows_core::Result<()> {
        Ok(())
    }
    fn OnGroupingParamChanged(&self, _: *const GUID, _: *const GUID) -> windows_core::Result<()> {
        Ok(())
    }
    fn OnStateChanged(&self, _: AudioSessionState) -> windows_core::Result<()> {
        self.notify(Event::SessionsChanged)
    }
    fn OnSessionDisconnected(&self, _: AudioSessionDisconnectReason) -> windows_core::Result<()> {
        self.notify(Event::SessionsChanged)
    }
}
pub(super) struct Watch {
    manager: IAudioSessionManager2,
    created: IAudioSessionNotification,
    events: IAudioSessionEvents,
    sessions: Vec<IAudioSessionControl>,
}
impl Drop for Watch {
    fn drop(&mut self) {
        unsafe {
            let _ = self.manager.UnregisterSessionNotification(&self.created);
            for c in &self.sessions {
                let _ = c.UnregisterAudioSessionNotification(&self.events);
            }
        }
    }
}
pub(super) fn watch(tx: &Tx) -> Result<Watch> {
    let manager = manager()?;
    let created: IAudioSessionNotification = Events(tx.clone()).into();
    let events = created.cast()?;
    unsafe { manager.RegisterSessionNotification(&created)? };
    let mut w = Watch {
        manager,
        created,
        events,
        sessions: vec![],
    };
    // Include inactive sessions so their first active transition wakes the panel.
    for c in controls(&w.manager)? {
        if unsafe { c.RegisterAudioSessionNotification(&w.events) }.is_ok() {
            w.sessions.push(c)
        }
    }
    Ok(w)
}
