use deckhand_core::{
    frame,
    model::{Command, Reply},
};
use std::{
    fs::{File, OpenOptions},
    io,
    os::windows::io::AsRawHandle,
    path::Path,
    process::{Child, Command as Process},
    thread,
    time::{Duration, Instant},
};
use windows_sys::Win32::{
    Foundation::*,
    System::{Pipes::GetNamedPipeServerProcessId, Threading::WaitForSingleObject},
};

pub struct Host {
    pub child: Child,
    path: String,
}
impl Host {
    pub fn start(exe: &Path, suffix: &str, dir: &Path, args: &[&str]) -> io::Result<Self> {
        assert!(!suffix.is_empty());
        let path = format!(r"\\.\pipe\{}", deckhand_host::pipe_name(suffix)?);
        let child = Process::new(exe)
            .args(args)
            .env_remove("DECKHAND_TRAY")
            .env("DECKHAND_TEST_INSTANCE", suffix)
            .env("DECKHAND_TEST_DATA_DIR", dir)
            .spawn()?;
        Ok(Self { child, path })
    }
    pub fn connect(&self) -> io::Result<File> {
        let start = Instant::now();
        loop {
            match OpenOptions::new().read(true).write(true).open(&self.path) {
                Ok(file) => {
                    let mut pid = 0;
                    if unsafe { GetNamedPipeServerProcessId(file.as_raw_handle(), &mut pid) } == 0
                        || pid != self.child.id()
                    {
                        return Err(io::Error::other("unexpected host process"));
                    }
                    return Ok(file);
                }
                Err(e)
                    if matches!(e.raw_os_error(), Some(2 | 231))
                        && start.elapsed() < Duration::from_secs(5) =>
                {
                    thread::sleep(Duration::from_millis(10))
                }
                Err(e) => return Err(e),
            }
        }
    }
    pub fn call(&self, c: &Command) -> deckhand_core::Result<Reply> {
        let mut pipe = self.connect()?;
        frame::write(&mut pipe, c)?;
        frame::read(pipe)
    }
    pub fn wait(&mut self) -> io::Result<()> {
        if unsafe { WaitForSingleObject(self.child.as_raw_handle(), 5000) } != WAIT_OBJECT_0
            || !self.child.wait()?.success()
        {
            return Err(io::Error::other("host did not exit cleanly"));
        }
        Ok(())
    }
}
impl Drop for Host {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}
