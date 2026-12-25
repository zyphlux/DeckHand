use deckhand_core::model::MediaState;
use std::{
    sync::{Arc, mpsc},
    thread,
};
use windows::{
    Foundation::TypedEventHandler,
    Media::Control::{
        GlobalSystemMediaTransportControlsSession as Session,
        GlobalSystemMediaTransportControlsSessionManager as Manager,
        GlobalSystemMediaTransportControlsSessionPlaybackStatus as Status,
    },
    Win32::System::WinRT::*,
};
use windows_core::Result;

type Notify = Arc<dyn Fn() + Send + Sync>;
struct Binding {
    session: Session,
    playback: Option<i64>,
    properties: Option<i64>,
}
impl Drop for Binding {
    fn drop(&mut self) {
        if let Some(t) = self.playback {
            let _ = self.session.RemovePlaybackInfoChanged(t);
        }
        if let Some(t) = self.properties {
            let _ = self.session.RemoveMediaPropertiesChanged(t);
        }
    }
}
struct Media {
    manager: Manager,
    current: Option<i64>,
    sessions: Option<i64>,
    binding: Option<Binding>,
    notify: Notify,
}
impl Drop for Media {
    fn drop(&mut self) {
        if let Some(t) = self.current {
            let _ = self.manager.RemoveCurrentSessionChanged(t);
        }
        if let Some(t) = self.sessions {
            let _ = self.manager.RemoveSessionsChanged(t);
        }
    }
}
macro_rules! handler {
    ($notify:expr) => {{
        let notify = $notify.clone();
        TypedEventHandler::new(move |_, _| {
            notify();
            Ok(())
        })
    }};
}
impl Media {
    fn new(notify: Notify) -> Result<Self> {
        let manager = Manager::RequestAsync()?.join()?;
        let current = manager.CurrentSessionChanged(&handler!(notify)).ok();
        let sessions = manager.SessionsChanged(&handler!(notify)).ok();
        Ok(Self {
            manager,
            current,
            sessions,
            binding: None,
            notify,
        })
    }
    fn read(&mut self) -> Result<MediaState> {
        let session = self
            .manager
            .GetCurrentSession()
            .inspect_err(|_| self.binding = None)?;
        if self.binding.as_ref().is_none_or(|b| b.session != session) {
            self.binding = Some(Binding {
                playback: session.PlaybackInfoChanged(&handler!(self.notify)).ok(),
                properties: session.MediaPropertiesChanged(&handler!(self.notify)).ok(),
                session: session.clone(),
            })
        }
        let info = session.GetPlaybackInfo()?;
        let controls = info.Controls()?;
        let props = session.TryGetMediaPropertiesAsync()?.join()?;
        Ok(MediaState {
            title: props.Title()?.to_string(),
            artist: props.Artist()?.to_string(),
            app: session.SourceAppUserModelId()?.to_string(),
            playing: info.PlaybackStatus()? == Status::Playing,
            can_previous: controls.IsPreviousEnabled()?,
            can_next: controls.IsNextEnabled()?,
        })
    }
    fn execute(&self, command: &str) -> Result<bool> {
        let session = self.manager.GetCurrentSession()?;
        match command {
            "media.next" => session.TrySkipNextAsync()?,
            "media.previous" => session.TrySkipPreviousAsync()?,
            "media.playpause" => session.TryTogglePlayPauseAsync()?,
            _ => return Ok(false),
        }
        .join()
    }
}

// Keep a single WinRT apartment alive while event handlers are registered.

type Job = Box<dyn FnOnce(&mut Media) + Send>;
pub struct Worker {
    tx: Option<mpsc::Sender<Job>>,
    worker: Option<thread::JoinHandle<()>>,
}
impl Worker {
    pub fn start(notify: Notify) -> Option<Self> {
        let (tx, rx) = mpsc::channel::<Job>();
        let (ready, started) = mpsc::channel();
        let worker = thread::Builder::new()
            .name("deckhand-media".into())
            .spawn(move || unsafe {
                if RoInitialize(RO_INIT_MULTITHREADED).is_err() {
                    return;
                }
                if let Ok(mut media) = Media::new(notify) {
                    let _ = ready.send(());
                    for job in rx {
                        job(&mut media)
                    }
                }
                RoUninitialize()
            })
            .ok()?;
        started.recv().ok()?;
        Some(Self {
            tx: Some(tx),
            worker: Some(worker),
        })
    }
    fn call<T: Send + 'static>(
        &self,
        f: impl FnOnce(&mut Media) -> T + Send + 'static,
    ) -> Option<T> {
        let (tx, rx) = mpsc::channel();
        self.tx
            .as_ref()?
            .send(Box::new(move |m| {
                let _ = tx.send(f(m));
            }))
            .ok()?;
        rx.recv().ok()
    }
    pub fn read(&self) -> Option<MediaState> {
        self.call(Media::read)?.ok()
    }
    pub fn execute(&self, command: String) -> bool {
        matches!(self.call(move |m| m.execute(&command)), Some(Ok(true)))
    }
}
impl Drop for Worker {
    fn drop(&mut self) {
        self.tx.take();
        if let Some(w) = self.worker.take() {
            let _ = w.join();
        }
    }
}
