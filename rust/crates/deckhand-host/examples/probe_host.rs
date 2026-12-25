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
    let mut host = Host::start(&exe, ".r3probe", temp.path(), &["--host"])?;
    let state = host.call(&Command::new("state.get"))?;
    let d = state.state.ok_or(state.message)?.devices;
    assert!(d.comms_sync.is_none());
    println!(
        "state.get: outputs={}, inputs={}, displays={}, bluetooth={}, default output={}",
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
    let reply = host.call(&Command::new("metrics.get"))?;
    let metrics = reply.metrics.ok_or(reply.message)?;
    println!(
        "metrics.get: {}, memory total={} bytes, error={:?}",
        reply.code, metrics.memory_total, metrics.error
    );
    let before = cpu_ticks(&host)?;
    thread::sleep(Duration::from_secs(5));
    println!(
        "CPU time during 5 s idle: {:.2} ms",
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
        "Working set after 5 s idle: {} bytes ({:.2} MiB)",
        info.WorkingSetSize,
        info.WorkingSetSize as f64 / 1048576.
    );
    let stop = host.call(&Command::new("host.stop"))?;
    host.wait()?;
    println!("host.stop: {}, exit 0", stop.code);
    Ok(())
}
