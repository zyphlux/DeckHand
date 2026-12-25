use super::{Error, Flow, Result, Role, enumerator, mta};
use std::{sync::mpsc, thread};
use windows::Win32::{
    Foundation::PROPERTYKEY,
    Media::Audio::{Endpoints::*, *},
};
use windows_core::{PCWSTR, implement};

/// Invalidation events. Re-read the current state after a burst of changes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Event {
    DefaultChanged(Flow, Role),
    StateChanged,
    Added,
    Removed,
    PropertyChanged,
    VolumeChanged,
    SessionsChanged,
}

#[implement(IMMNotificationClient)]
struct Client(mpsc::Sender<Option<Event>>);

impl Client_Impl {
    fn queue(&self, event: Event) -> windows_core::Result<()> {
        let _ = self.0.send(Some(event));
        Ok(())
    }
}

impl IMMNotificationClient_Impl for Client_Impl {
    fn OnDeviceStateChanged(&self, _: &PCWSTR, _: DEVICE_STATE) -> windows_core::Result<()> {
        self.queue(Event::StateChanged)
    }
    fn OnDeviceAdded(&self, _: &PCWSTR) -> windows_core::Result<()> {
        self.queue(Event::Added)
    }
    fn OnDeviceRemoved(&self, _: &PCWSTR) -> windows_core::Result<()> {
        self.queue(Event::Removed)
    }
    fn OnPropertyValueChanged(&self, _: &PCWSTR, _: &PROPERTYKEY) -> windows_core::Result<()> {
        self.queue(Event::PropertyChanged)
    }
    fn OnDefaultDeviceChanged(
        &self,
        flow: EDataFlow,
        role: ERole,
        _: &PCWSTR,
    ) -> windows_core::Result<()> {
        let flow = if flow == eRender {
            Flow::Output
        } else if flow == eCapture {
            Flow::Input
        } else {
            return Ok(());
        };
        let role = if role == eMultimedia {
            Role::Multimedia
        } else if role == eCommunications {
            Role::Communications
        } else if role == eConsole {
            Role::Console
        } else {
            return Ok(());
        };
        self.queue(Event::DefaultChanged(flow, role))
    }
}

#[implement(IAudioEndpointVolumeCallback)]
struct VolumeClient(mpsc::Sender<Option<Event>>);
impl IAudioEndpointVolumeCallback_Impl for VolumeClient_Impl {
    fn OnNotify(&self, _: *mut AUDIO_VOLUME_NOTIFICATION_DATA) -> windows_core::Result<()> {
        let _ = self.0.send(Some(Event::VolumeChanged));
        Ok(())
    }
}
struct Master(IAudioEndpointVolume, IAudioEndpointVolumeCallback);
impl Drop for Master {
    fn drop(&mut self) {
        unsafe {
            let _ = self.0.UnregisterControlChangeNotify(&self.1);
        }
    }
}
fn masters(en: &IMMDeviceEnumerator, tx: &mpsc::Sender<Option<Event>>) -> Vec<Master> {
    [eRender, eCapture]
        .into_iter()
        .filter_map(|flow| unsafe {
            let device = en.GetDefaultAudioEndpoint(flow, eMultimedia).ok()?;
            let endpoint = super::volume(&device).ok()?;
            let callback: IAudioEndpointVolumeCallback = VolumeClient(tx.clone()).into();
            endpoint.RegisterControlChangeNotify(&callback).ok()?;
            Some(Master(endpoint, callback))
        })
        .collect()
}

struct Registration(IMMDeviceEnumerator, IMMNotificationClient);
impl Drop for Registration {
    fn drop(&mut self) {
        unsafe {
            let _ = self.0.UnregisterEndpointNotificationCallback(&self.1);
        }
    }
}

/// Dropping the handle requests unregistration on the owning MTA thread.
pub struct Subscription {
    tx: mpsc::Sender<Option<Event>>,
    worker: Option<thread::JoinHandle<Result<()>>>,
}
impl Drop for Subscription {
    fn drop(&mut self) {
        let _ = self.tx.send(None);
        if let Some(worker) = self.worker.take()
            && worker.thread().id() != thread::current().id()
        {
            let _ = worker.join();
        }
    }
}

/// Register synchronously and dispatch events off the audio-service thread.
pub fn watch(handler: impl FnMut(Event) + Send + 'static) -> Result<Subscription> {
    start(handler, false)
}
pub fn watch_with_volume(handler: impl FnMut(Event) + Send + 'static) -> Result<Subscription> {
    start(handler, true)
}
fn start(mut handler: impl FnMut(Event) + Send + 'static, volume: bool) -> Result<Subscription> {
    let (tx, rx) = mpsc::channel();
    let sender = tx.clone();
    let (ready, status) = mpsc::channel();
    let worker = thread::Builder::new().spawn(move || {
        mta(move || {
            let en = enumerator()?;
            let client: IMMNotificationClient = Client(sender.clone()).into();
            unsafe { en.RegisterEndpointNotificationCallback(&client)? };
            let registration = Registration(en, client);
            let mut sessions = volume
                .then(|| super::sessions::watch(&sender).ok())
                .flatten();
            let mut bindings = volume.then(|| masters(&registration.0, &sender));
            ready.send(()).map_err(|_| Error::Stopped)?;
            while let Ok(Some(event)) = rx.recv() {
                if let Some(current) = &mut bindings
                    && matches!(
                        event,
                        Event::DefaultChanged(_, Role::Multimedia)
                            | Event::StateChanged
                            | Event::Added
                            | Event::Removed
                    )
                {
                    *current = masters(&registration.0, &sender);
                }
                if volume
                    && matches!(
                        event,
                        Event::SessionsChanged
                            | Event::DefaultChanged(Flow::Output, Role::Multimedia)
                            | Event::StateChanged
                            | Event::Added
                            | Event::Removed
                    )
                {
                    sessions = super::sessions::watch(&sender).ok();
                }
                handler(event);
            }
            drop(sessions);
            Ok(())
        })
    })?;
    if status.recv().is_err() {
        worker.join().map_err(|_| Error::Stopped)??;
        return Err(Error::Stopped);
    }
    Ok(Subscription {
        tx,
        worker: Some(worker),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn callback_accepts_null_default_ids_and_preserves_roles() -> windows_core::Result<()> {
        let (tx, rx) = mpsc::channel();
        let client: IMMNotificationClient = Client(tx).into();
        unsafe {
            client.OnDefaultDeviceChanged(eRender, eCommunications, PCWSTR::null())?;
            client.OnDefaultDeviceChanged(eCapture, eMultimedia, PCWSTR::null())?;
        }
        assert_eq!(
            rx.try_recv(),
            Ok(Some(Event::DefaultChanged(
                Flow::Output,
                Role::Communications
            )))
        );
        assert_eq!(
            rx.try_recv(),
            Ok(Some(Event::DefaultChanged(Flow::Input, Role::Multimedia)))
        );
        Ok(())
    }
}
