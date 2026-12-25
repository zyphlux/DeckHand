//! A single latest snapshot, independent wake events and no per-client queues.
use deckhand_core::model::StateEnvelope;
use std::{
    io,
    os::windows::io::{AsRawHandle, OwnedHandle},
    sync::{Arc, Mutex, Weak},
};
use windows_sys::Win32::System::Threading::SetEvent;

#[derive(Default)]
struct State {
    listeners: Vec<Weak<OwnedHandle>>,
    latest: Option<Arc<StateEnvelope>>,
    written: i64,
    dirty: bool,
}
impl State {
    fn wake(&mut self) {
        self.listeners.retain(|weak| {
            let Some(event) = weak.upgrade() else {
                return false;
            };
            unsafe {
                SetEvent(event.as_raw_handle());
            }
            true
        });
    }
}

#[derive(Default)]
pub(crate) struct Hub {
    state: Mutex<State>,
    refresh: Mutex<()>,
}
impl Hub {
    pub fn subscribe(&self) -> io::Result<Option<Arc<OwnedHandle>>> {
        let mut s = self
            .state
            .lock()
            .map_err(|_| io::Error::other("订阅服务异常"))?;
        s.listeners.retain(|w| w.strong_count() > 0);
        if s.listeners.len() >= 8 {
            return Ok(None);
        }
        let event = Arc::new(crate::pipe::event()?);
        s.listeners.push(Arc::downgrade(&event));
        Ok(Some(event))
    }
    pub fn changed(&self) {
        if let Ok(mut s) = self.state.lock() {
            s.dirty = true;
            s.wake();
        }
    }
    pub fn written(&self, state: &StateEnvelope) {
        if let Ok(mut s) = self.state.lock() {
            s.written = state.sequence;
            s.latest = Some(Arc::new(state.clone()));
            s.wake();
        }
    }
    // Only one reader refreshes a burst. Never hold the notification lock across device I/O.
    pub fn next(
        &self,
        previous: &StateEnvelope,
        observe: impl Fn() -> Option<StateEnvelope>,
    ) -> Option<Arc<StateEnvelope>> {
        let _refresh = self.refresh.lock().ok()?;
        let dirty = std::mem::take(&mut self.state.lock().ok()?.dirty);
        if dirty && let Some(snapshot) = observe() {
            let mut s = self.state.lock().ok()?;
            if s.latest
                .as_ref()
                .is_none_or(|old| old.sequence < snapshot.sequence)
            {
                s.latest = Some(Arc::new(snapshot));
            }
        }
        let s = self.state.lock().ok()?;
        let latest = s.latest.as_ref()?;
        (latest.sequence > previous.sequence
            && (s.written > previous.sequence || latest.devices != previous.devices))
            .then(|| latest.clone())
    }
}

#[test]
fn notifications_share_one_read_and_ignore_unchanged_devices() {
    use deckhand_core::{command::CommandService, sim::SimulatedAdapter};
    let service = CommandService::new(SimulatedAdapter::default());
    let hub = Hub::default();
    let first = service.observe().unwrap();
    hub.changed();
    assert!(hub.next(&first, || service.observe()).is_none());
    let mut changed = first.clone();
    changed.sequence += 2;
    changed.devices.audio.muted = !changed.devices.audio.muted;
    hub.changed();
    hub.changed();
    assert_eq!(
        *hub.next(&first, || Some(changed.clone())).unwrap(),
        changed
    );
    assert_eq!(
        *hub.next(&first, || panic!("duplicate refresh")).unwrap(),
        changed
    );
    assert!(hub.next(&changed, || panic!("idle refresh")).is_none());
}
