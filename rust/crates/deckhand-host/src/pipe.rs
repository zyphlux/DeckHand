//! Eight workers each own one overlapped pipe. A manual-reset event wakes all
//! pending accepts, reads and writes on shutdown. No idle timers or polling.
use crate::{owned, wide};
use deckhand_core::{
    frame,
    model::{Command, Reply},
};
use std::{
    io::{self, Read, Write},
    os::windows::io::{AsRawHandle, OwnedHandle},
    ptr::{null, null_mut},
    thread,
    time::{Duration, Instant},
};
use windows_sys::Win32::{
    Foundation::*,
    Security::{Authorization::*, SECURITY_ATTRIBUTES},
    Storage::FileSystem::*,
    System::{IO::*, Pipes::*, Threading::*},
};

const INSTANCES: u32 = 8;
const TIMEOUT: Duration = Duration::from_secs(30);

fn event() -> io::Result<OwnedHandle> {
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

fn worker(
    path: &[u16],
    sid: &str,
    stop: &OwnedHandle,
    dispatch: &impl Fn(Command) -> (Reply, bool),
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
        client.deadline = Some(Instant::now() + TIMEOUT);
        if let Ok(command) = frame::read(&mut client) {
            let (reply, stopping) = dispatch(command);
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
    dispatch: impl Fn(Command) -> (Reply, bool) + Sync,
) -> io::Result<()> {
    let path = wide(&format!(r"\\.\pipe\{name}"));
    let stop = event()?;
    thread::scope(|scope| {
        let mut workers = vec![];
        for _ in 0..INSTANCES {
            let task = thread::Builder::new().spawn_scoped(scope, || {
                let result = worker(&path, sid, &stop, &dispatch);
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
