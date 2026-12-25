//! Grow to eight request workers plus eight subscription slots on demand. A manual-reset event wakes all
//! pending accepts, reads and writes on shutdown. No idle timers or polling.
use crate::{owned, push::Hub, wide};
use deckhand_core::model::StateEnvelope;
use deckhand_core::{
    frame,
    model::{Command, Reply},
};
use std::{
    io::{self, Read, Write},
    os::windows::io::{AsRawHandle, OwnedHandle},
    ptr::{null, null_mut},
    sync::atomic::{AtomicU32, Ordering},
    thread,
    time::{Duration, Instant},
};
use windows_sys::Win32::{
    Foundation::*,
    Security::{Authorization::*, SECURITY_ATTRIBUTES},
    Storage::FileSystem::*,
    System::{IO::*, Pipes::*, Threading::*},
};

const INSTANCES: u32 = 16;
const TIMEOUT: Duration = Duration::from_secs(30);

pub(crate) fn event() -> io::Result<OwnedHandle> {
    unsafe { owned(CreateEventW(null(), 1, 0, null())) }
}

fn create(path: &[u16], sid: &str) -> io::Result<OwnedHandle> {
    // Explicit owner matters for elevated processes and .NET CurrentUserOnly clients.
    let sddl = wide(&format!("O:{sid}D:P(A;;GA;;;{sid})"));
    unsafe {
        let mut sd = null_mut();
        if ConvertStringSecurityDescriptorToSecurityDescriptorW(
            sddl.as_ptr(),
            SDDL_REVISION_1,
            &mut sd,
            null_mut(),
        ) == 0
        {
            return Err(io::Error::last_os_error());
        }
        let security = SECURITY_ATTRIBUTES {
            nLength: size_of::<SECURITY_ATTRIBUTES>() as u32,
            lpSecurityDescriptor: sd,
            bInheritHandle: 0,
        };
        let result = owned(CreateNamedPipeW(
            path.as_ptr(),
            PIPE_ACCESS_DUPLEX | FILE_FLAG_OVERLAPPED,
            PIPE_TYPE_BYTE | PIPE_REJECT_REMOTE_CLIENTS,
            INSTANCES,
            4096,
            4096,
            0,
            &security,
        ));
        LocalFree(sd);
        result
    }
}

struct Connection<'a> {
    pipe: OwnedHandle,
    stop: &'a OwnedHandle,
    done: &'a OwnedHandle,
    deadline: Option<Instant>,
}
impl Connection<'_> {
    fn io(&self, start: impl FnOnce(HANDLE, *mut OVERLAPPED) -> i32) -> io::Result<usize> {
        let pipe = self.pipe.as_raw_handle();
        let stop = self.stop.as_raw_handle();
        let done = self.done.as_raw_handle();
        let mut op = OVERLAPPED {
            hEvent: done,
            ..Default::default()
        };
        unsafe {
            if WaitForSingleObject(stop, 0) == WAIT_OBJECT_0
                || self.deadline.is_some_and(|d| d <= Instant::now())
            {
                return Err(io::ErrorKind::TimedOut.into());
            }
            if start(pipe, &mut op) == 0 {
                match GetLastError() {
                    ERROR_PIPE_CONNECTED if self.deadline.is_none() => return Ok(0),
                    ERROR_IO_PENDING => (),
                    e => return Err(io::Error::from_raw_os_error(e as i32)),
                }
                let wait = self.deadline.map_or(INFINITE, |d| {
                    d.saturating_duration_since(Instant::now()).as_millis() as u32
                });
                if WaitForMultipleObjects(2, [stop, done].as_ptr(), 0, wait) != WAIT_OBJECT_0 + 1 {
                    // Cancellation races completion. Drain it before either the caller's
                    // buffer or the stack OVERLAPPED can go out of scope.
                    CancelIoEx(pipe, &op);
                    GetOverlappedResult(pipe, &op, &mut 0, 1);
                    return Err(io::ErrorKind::TimedOut.into());
                }
            }
            let mut bytes = 0;
            if GetOverlappedResult(pipe, &op, &mut bytes, 1) == 0 {
                return Err(io::Error::last_os_error());
            }
            Ok(bytes as usize)
        }
    }
}
impl Read for Connection<'_> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        self.io(|p, op| unsafe { ReadFile(p, buf.as_mut_ptr(), buf.len() as u32, null_mut(), op) })
    }
}
impl Write for Connection<'_> {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        self.io(|p, op| unsafe { WriteFile(p, buf.as_ptr(), buf.len() as u32, null_mut(), op) })
    }
    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

struct Server<D, O> {
    busy: AtomicU32,
    accepted: OwnedHandle,
    hub: std::sync::Arc<Hub>,
    dispatch: D,
    observe: O,
}

struct Busy<'a>(&'a AtomicU32);
impl Drop for Busy<'_> {
    fn drop(&mut self) {
        self.0.fetch_sub(1, Ordering::SeqCst);
    }
}

impl Connection<'_> {
    // A pending one-byte read detects an idle peer closing. The stream is server-only.
    fn wait_change(&self, signal: &OwnedHandle) -> bool {
        let pipe = self.pipe.as_raw_handle();
        let mut byte = 0u8;
        let mut op = OVERLAPPED {
            hEvent: self.done.as_raw_handle(),
            ..Default::default()
        };
        unsafe {
            if ReadFile(pipe, &mut byte, 1, null_mut(), &mut op) != 0
                || GetLastError() != ERROR_IO_PENDING
            {
                return false;
            }
            let handles = [self.stop.as_raw_handle(), op.hEvent, signal.as_raw_handle()];
            let wait = WaitForMultipleObjects(3, handles.as_ptr(), 0, INFINITE);
            CancelIoEx(pipe, &op);
            GetOverlappedResult(pipe, &op, &mut 0, 1) == 0
                && GetLastError() == ERROR_OPERATION_ABORTED
                && wait == WAIT_OBJECT_0 + 2
        }
    }
    fn stream(
        &mut self,
        c: Command,
        server: &Server<impl Fn(Command) -> (Reply, bool), impl Fn() -> Option<StateEnvelope>>,
    ) -> io::Result<()> {
        let signal = server.hub.subscribe()?;
        // Reject excess streams without a device read or an entry in the replay cache.
        let mut reply = if signal.is_none() && c.version == 1 {
            Reply {
                id: c.id,
                success: false,
                code: "BUSY".into(),
                message: "订阅连接已满".into(),
                state: None,
                metrics: None,
                value: None,
            }
        } else {
            (server.dispatch)(c).0
        };
        loop {
            self.deadline = Some(Instant::now() + Duration::from_secs(2));
            if frame::write(&mut *self, &reply).is_err() {
                break;
            }
            let (Some(signal), Some(previous)) = (&signal, &reply.state) else {
                break;
            };
            let mut next = Instant::now() + Duration::from_millis(100);
            loop {
                if !self.wait_change(signal) {
                    return Ok(());
                }
                let delay = next.saturating_duration_since(Instant::now());
                unsafe {
                    if WaitForSingleObject(
                        self.stop.as_raw_handle(),
                        delay.as_nanos().div_ceil(1_000_000) as u32,
                    ) != WAIT_TIMEOUT
                    {
                        return Ok(());
                    }
                    ResetEvent(signal.as_raw_handle());
                }
                if let Some(snapshot) = server.hub.next(previous, &server.observe) {
                    reply.state = Some((*snapshot).clone());
                    break;
                }
                next = Instant::now() + Duration::from_millis(100);
            }
        }
        Ok(())
    }
}

fn worker(
    path: &[u16],
    sid: &str,
    stop: &OwnedHandle,
    server: &Server<impl Fn(Command) -> (Reply, bool), impl Fn() -> Option<StateEnvelope>>,
) -> io::Result<()> {
    let done = event()?;
    while unsafe { WaitForSingleObject(stop.as_raw_handle(), 0) } == WAIT_TIMEOUT {
        let mut client = Connection {
            pipe: create(path, sid)?,
            stop,
            done: &done,
            deadline: None,
        };
        if let Err(e) = client.io(|p, op| unsafe { ConnectNamedPipe(p, op) }) {
            if e.kind() == io::ErrorKind::TimedOut {
                break;
            }
            if e.raw_os_error() == Some(ERROR_NO_DATA as i32) {
                continue;
            }
            return Err(e);
        }
        server.busy.fetch_add(1, Ordering::SeqCst);
        let _busy = Busy(&server.busy);
        unsafe { SetEvent(server.accepted.as_raw_handle()) };
        client.deadline = Some(Instant::now() + TIMEOUT);
        if let Ok(command) = frame::read::<Command>(&mut client) {
            if command.r#type == "state.subscribe" {
                let _ = client.stream(command, server);
                continue;
            }
            let (reply, stopping) = (server.dispatch)(command);
            let _ = frame::write(&mut client, &reply);
            // Closing (without DisconnectNamedPipe) preserves queued reply bytes.
            drop(client);
            if stopping {
                thread::sleep(Duration::from_millis(300));
                break;
            }
        }
    }
    Ok(())
}

pub(crate) fn serve(
    name: &str,
    sid: &str,
    stop: &OwnedHandle,
    hub: std::sync::Arc<Hub>,
    dispatch: impl Fn(Command) -> (Reply, bool) + Sync,
    observe: impl Fn() -> Option<StateEnvelope> + Sync,
) -> io::Result<()> {
    let path = wide(&format!(r"\\.\pipe\{name}"));
    let server = Server {
        busy: AtomicU32::new(0),
        accepted: unsafe { owned(CreateEventW(null(), 0, 0, null()))? },
        hub,
        dispatch,
        observe,
    };
    thread::scope(|scope| {
        let mut workers = vec![];
        let signals = [stop.as_raw_handle(), server.accepted.as_raw_handle()];
        'grow: for count in 0..INSTANCES {
            // Keep two spare listeners, retaining workers up to peak concurrency.
            while count >= server.busy.load(Ordering::SeqCst) + 2 {
                match unsafe { WaitForMultipleObjects(2, signals.as_ptr(), 0, INFINITE) } {
                    WAIT_OBJECT_0 => break 'grow,
                    WAIT_FAILED => {
                        let error = io::Error::last_os_error();
                        unsafe { SetEvent(stop.as_raw_handle()) };
                        return Err(error);
                    }
                    _ => (),
                }
            }
            let task = thread::Builder::new().spawn_scoped(scope, || {
                let result = worker(&path, sid, stop, &server);
                unsafe {
                    SetEvent(stop.as_raw_handle());
                }
                result
            });
            match task {
                Ok(t) => workers.push(t),
                Err(e) => {
                    unsafe {
                        SetEvent(stop.as_raw_handle());
                    }
                    return Err(e);
                }
            }
        }
        for t in workers {
            t.join().map_err(|_| io::Error::other("管道服务异常"))??;
        }
        Ok(())
    })
}

#[test]
fn frame_limits() {
    for n in [-1, 0, frame::MAXIMUM_BYTES as i32 + 1] {
        assert!(frame::read::<Command>(&n.to_le_bytes()[..]).is_err());
    }
    let mut buf = vec![];
    let mut s = "a".repeat(frame::MAXIMUM_BYTES - 2);
    frame::write(&mut buf, &s).unwrap();
    assert_eq!(frame::read::<String>(&buf[..]).unwrap(), s);
    s.push('a');
    assert!(frame::write(Vec::new(), &s).is_err());
}
