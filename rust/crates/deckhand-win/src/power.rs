use deckhand_core::{Error::Invalid, Result, model::PowerState};
use std::{
    ffi::c_void,
    sync::{Arc, mpsc},
    thread,
};
use windows::Win32::System::Power::*;
use windows_core::GUID;

// The SDK import library omits these Windows 11 exports.
#[link(name = "powrprof", kind = "raw-dylib")]
unsafe extern "system" {
    fn PowerGetEffectiveOverlayScheme(scheme: *mut GUID) -> u32;
    fn PowerSetActiveOverlayScheme(scheme: *const GUID) -> u32;
}
const MODES: [(&str, GUID); 3] = [
    ("balanced", GUID::zeroed()),
    (
        "efficiency",
        GUID::from_u128(0x961cc777_2547_4f9d_8174_7d86181b8a7a),
    ),
    (
        "performance",
        GUID::from_u128(0xded574b5_45a0_4f42_8737_46345c09c238),
    ),
];
pub fn read() -> Option<PowerState> {
    let mut scheme = GUID::zeroed();
    let mut status = SYSTEM_POWER_STATUS::default();
    unsafe {
        if PowerGetEffectiveOverlayScheme(&mut scheme) != 0 {
            return None;
        }
        GetSystemPowerStatus(&mut status).ok()?;
    }
    let (mode, _) = MODES.iter().find(|(_, guid)| *guid == scheme)?;
    Some(PowerState {
        mode: (*mode).into(),
        on_battery: status.ACLineStatus == 0,
    })
}
pub fn set(mode: &str) -> Result<()> {
    let (_, guid) = MODES
        .iter()
        .find(|(name, _)| *name == mode)
        .ok_or(Invalid("电源模式无效"))?;
    if unsafe { PowerSetActiveOverlayScheme(guid) } != 0 {
        return Err(Invalid("无法切换电源模式"));
    }
    Ok(())
}

type Callback = Arc<dyn Fn() + Send + Sync>;
unsafe extern "system" fn changed(_: EFFECTIVE_POWER_MODE, context: *const c_void) {
    // The registration owns the boxed callback until synchronous unregister.
    let callback = unsafe { &*context.cast::<Callback>() };
    callback()
}
pub struct Watch {
    handle: usize,
    callback: Option<Box<Callback>>,
}
impl Watch {
    pub fn new(callback: Callback) -> Option<Self> {
        let callback = Box::new(callback);
        let mut handle = std::ptr::null_mut();
        unsafe {
            PowerRegisterForEffectivePowerModeNotifications(
                2,
                Some(changed),
                Some(std::ptr::from_ref(&*callback).cast()),
                &mut handle,
            )
            .ok()?
        };
        Some(Self {
            handle: handle as usize,
            callback: Some(callback),
        })
    }
}
impl Drop for Watch {
    fn drop(&mut self) {
        if unsafe { PowerUnregisterFromEffectivePowerModeNotifications(self.handle as *const _) }
            .is_err()
        {
            // Windows may still call this context.
            std::mem::forget(self.callback.take());
        }
    }
}

// Execution state belongs to the calling thread, never a transient pipe worker.
pub struct Awake(mpsc::Sender<()>, Option<thread::JoinHandle<()>>);
impl Awake {
    pub fn start() -> Result<Self> {
        let (tx, rx) = mpsc::channel();
        let (ready, started) = mpsc::channel();
        let worker =
            thread::Builder::new()
                .name("deckhand-awake".into())
                .spawn(move || unsafe {
                    let ok = SetThreadExecutionState(
                        ES_CONTINUOUS | ES_SYSTEM_REQUIRED | ES_DISPLAY_REQUIRED,
                    )
                    .0 != 0;
                    let _ = ready.send(ok);
                    if ok {
                        let _ = rx.recv();
                        SetThreadExecutionState(ES_CONTINUOUS);
                    }
                })?;
        if started.recv() != Ok(true) {
            return Err(Invalid("无法保持唤醒"));
        }
        Ok(Self(tx, Some(worker)))
    }
}
impl Drop for Awake {
    fn drop(&mut self) {
        let _ = self.0.send(());
        if let Some(worker) = self.1.take() {
            let _ = worker.join();
        }
    }
}
