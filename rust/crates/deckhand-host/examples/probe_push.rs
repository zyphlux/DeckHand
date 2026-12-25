//! Run after cargo build --release -p deckhand-host.
#[path = "../tests/support/mod.rs"]
mod support;
use deckhand_core::model::Command;
use std::{env, io, os::windows::io::AsRawHandle, thread, time::Duration};
use support::Host;
use windows_sys::Win32::Foundation::FILETIME;
use windows_sys::Win32::System::ProcessStatus::{GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS};
use windows_sys::Win32::System::Threading::GetProcessTimes;

fn cpu_ticks(host: &Host) -> io::Result<u64> {
    let (mut start, mut end, mut kernel, mut user) = Default::default();
    if unsafe {
        GetProcessTimes(
            host.child.as_raw_handle(),
            &mut start,
            &mut end,
            &mut kernel,
            &mut user,
        )
    } == 0
    {
        return Err(io::Error::last_os_error());
    }
    let ticks = |t: FILETIME| (u64::from(t.dwHighDateTime) << 32) | u64::from(t.dwLowDateTime);
    Ok(ticks(kernel) + ticks(user))
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let exe = env::current_exe()?
        .parent()
        .and_then(|p| p.parent())
        .ok_or("missing target directory")?
        .join("deckhand-host.exe");
    let temp = tempfile::tempdir()?;
    let suffix = format!(".push.{}", uuid::Uuid::new_v4());
    let mut host = Host::start(&exe, &suffix, temp.path(), &["--host"])?;
    let mut stream = host.connect()?;
    let command = Command::new("state.subscribe");
    deckhand_core::frame::write(&mut stream, &command)?;
    let state: deckhand_core::model::Reply = deckhand_core::frame::read(&mut stream)?;
    assert_eq!(state.id, command.id);
    println!(
        "state.subscribe: {}, sequence={}",
        state.code,
        state.state.as_ref().ok_or("missing state")?.sequence
    );
    let d = state.state.ok_or(state.message)?.devices;
    assert!(d.comms_sync.is_none());
    println!(
        "devices: outputs={}, inputs={}, displays={}, bluetooth={}, default output={}",
        d.audio.devices.len(),
        d.input.as_ref().map_or(0, |a| a.devices.len()),
        d.displays.len(),
        d.bluetooth.len(),
        d.audio
            .devices
            .iter()
            .find(|a| a.is_default)
            .map_or("(none)", |a| &a.name)
    );
    for error in [
        d.audio.error,
        d.input.and_then(|a| a.error),
        d.bluetooth_error,
    ]
    .into_iter()
    .flatten()
    .chain(d.displays.into_iter().filter_map(|d| d.error))
    {
        println!("device: {error}");
    }
    let (tx, rx) = std::sync::mpsc::channel();
    let reader = thread::spawn(move || {
        while let Ok(reply) = deckhand_core::frame::read::<deckhand_core::model::Reply>(&mut stream)
        {
            assert_eq!(reply.id, command.id);
            assert!(reply.success && reply.state.is_some());
            if tx.send(()).is_err() {
                break;
            }
        }
    });
    let before = cpu_ticks(&host)?;
    thread::sleep(Duration::from_secs(10));
    assert!(!reader.is_finished(), "stream disconnected");
    println!("Pushes during 10 s: {}", rx.try_iter().count());
    println!(
        "CPU time during 10 s idle: {:.2} ms",
        (cpu_ticks(&host)? - before) as f64 / 10000.
    );
    let mut info = PROCESS_MEMORY_COUNTERS::default();
    if unsafe {
        GetProcessMemoryInfo(
            host.child.as_raw_handle(),
            &mut info,
            size_of::<PROCESS_MEMORY_COUNTERS>() as u32,
        )
    } == 0
    {
        return Err(io::Error::last_os_error().into());
    }
    println!(
        "Working set after 10 s idle: {} bytes ({:.2} MiB)",
        info.WorkingSetSize,
        info.WorkingSetSize as f64 / 1048576.
    );
    let stop = host.call(&Command::new("host.stop"))?;
    host.wait()?;
    reader.join().map_err(|_| "reader failed")?;
    println!("host.stop: {}, exit 0", stop.code);
    Ok(())
}
