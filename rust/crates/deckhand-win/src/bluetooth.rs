use deckhand_core::model::BluetoothItem;
use windows::{
    Devices::Enumeration::DeviceInformation,
    Foundation::TypedEventHandler,
    Media::Audio::{
        AudioPlaybackConnection as Connection, AudioPlaybackConnectionOpenResultStatus as Status,
        AudioPlaybackConnectionState as State,
    },
    Win32::System::WinRT::{RO_INIT_MULTITHREADED, RoInitialize, RoUninitialize},
    core::{HSTRING, IInspectable},
};

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("蓝牙音频操作失败：{0}")]
    Windows(#[from] windows::core::Error),
    #[error("无法为该设备建立音频接收")]
    Unavailable,
    #[error("蓝牙音频连接失败：{0}")]
    Open(&'static str),
}

// Keep this guard on the initializing thread, alive through the last COM release.
struct Apartment(std::marker::PhantomData<std::rc::Rc<()>>);
impl Apartment {
    fn new() -> Result<Self, Error> {
        unsafe { RoInitialize(RO_INIT_MULTITHREADED)? };
        Ok(Self(std::marker::PhantomData))
    }
}
impl Drop for Apartment {
    fn drop(&mut self) {
        unsafe { RoUninitialize() }
    }
}

/// Call on an MTA worker. WinRT's playback selector filters compatible paired devices.
pub fn read() -> Result<Vec<BluetoothItem>, Error> {
    let _apartment = Apartment::new()?;
    let devices =
        DeviceInformation::FindAllAsyncAqsFilter(&Connection::GetDeviceSelector()?)?.join()?;
    (0..devices.Size()?)
        .map(|i| {
            let device = devices.GetAt(i)?;
            Ok(BluetoothItem {
                id: device.Id()?.to_string(),
                name: device.Name()?.to_string(),
            })
        })
        .collect()
}

struct Session {
    connection: Connection,
    token: Option<i64>,
}
impl Drop for Session {
    fn drop(&mut self) {
        if let Some(token) = self.token.take() {
            let _ = self.connection.RemoveStateChanged(token);
        }
        let _ = self.connection.Close();
    }
}

/// Own on a single MTA worker. Notifications may arrive on WinRT threads.
pub struct BluetoothAudio {
    session: Option<Session>,
    _apartment: Apartment,
}
impl BluetoothAudio {
    pub fn new() -> Result<Self, Error> {
        Ok(Self {
            session: None,
            _apartment: Apartment::new()?,
        })
    }

    pub fn connected_device_id(&self) -> Result<Option<String>, Error> {
        if let Some(s) = &self.session
            && s.connection.State()? == State::Opened
        {
            return Ok(Some(s.connection.DeviceId()?.to_string()));
        }
        Ok(None)
    }

    pub fn disconnect(&mut self) {
        self.session = None;
    }

    pub fn connect(
        &mut self,
        id: &str,
        notify: impl Fn(&'static str) + Send + Sync + 'static,
    ) -> Result<(), Error> {
        self.disconnect();
        let connection =
            Connection::TryCreateFromId(&HSTRING::from(id)).map_err(|_| Error::Unavailable)?;
        let mut session = Session {
            connection,
            token: None,
        };
        let notify = std::sync::Arc::new(notify);
        let callback = notify.clone();
        let handler = TypedEventHandler::<Connection, IInspectable>::new(move |sender, _| {
            if let Some(sender) = sender.as_ref() {
                callback(if sender.State()? == State::Opened {
                    "蓝牙音频已建立"
                } else {
                    "蓝牙音频已断开"
                });
            }
            Ok(())
        });
        session.token = Some(session.connection.StateChanged(&handler)?);
        session.connection.StartAsync()?.join()?;
        match session.connection.OpenAsync()?.join()?.Status()? {
            Status::Success => (),
            Status::RequestTimedOut => return Err(Error::Open("请求超时")),
            Status::DeniedBySystem => return Err(Error::Open("系统拒绝")),
            _ => return Err(Error::Open("未知错误")),
        }
        self.session = Some(session);
        notify("蓝牙音频已建立");
        Ok(())
    }
}
