//! cargo build --release -p deckhand-host --bins --example probe_mem
//! Run target/release/examples/probe_mem.exe. Never enables communication sync.
#[path = "../tests/support/mod.rs"]
mod support;

use deckhand_core::{
    frame,
    model::{Command, Reply},
};
use std::{env, io, process, thread, time::Duration};
use support::Host;

fn sample(host: &Host, phase: &str) -> io::Result<()> {
    thread::sleep(Duration::from_secs(5));
    println!("{phase}");
    // Query the child only. PowerShell and its own modules stay outside the host.
    let status = process::Command::new("powershell.exe")
        .args(["-NoProfile", "-NonInteractive", "-Command"])
        .arg(format!(r#"
            $ErrorActionPreference = 'Stop'
            $p = Get-Process -Id {}
            'working_set={{0}} private_bytes={{1}} threads={{2}} modules={{3}}' -f $p.WorkingSet64, $p.PrivateMemorySize64, $p.Threads.Count, $p.Modules.Count
            ($p.Modules.ModuleName -match 'audio|bluetooth|mmdevapi|winrt|devices|combase|dxva2') -join ', '
            $cpu = $p.TotalProcessorTime.TotalMilliseconds
            Start-Sleep -Seconds 2
            $p.Refresh()
            'idle_cpu_ms_in_2s={{0}}' -f ($p.TotalProcessorTime.TotalMilliseconds - $cpu)
        "#, host.child.id()))
        .status()?;
    if !status.success() {
        return Err(io::Error::other("Get-Process failed"));
    }
    Ok(())
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let exe = env::current_exe()?
        .parent()
        .and_then(|p| p.parent())
        .ok_or("missing target directory")?
        .join("deckhand-host.exe");
    let temp = tempfile::tempdir()?;
    let suffix = format!(".mem.{}", uuid::Uuid::new_v4());
    let mut host = Host::start(&exe, &suffix, temp.path(), &["--host"])?;
    sample(&host, "startup")?;
    let mut pipe = host.connect()?;
    frame::write(&mut pipe, &Command::new("state.subscribe"))?;
    let reply: Reply = frame::read(&mut pipe)?;
    assert!(reply.success && reply.state.is_some());
    sample(&host, "subscribed")?;
    for _ in 0..5 {
        assert!(host.call(&Command::new("state.get"))?.state.is_some());
    }
    sample(&host, "after five more snapshots")?;
    drop(pipe);
    assert!(host.call(&Command::new("host.stop"))?.success);
    host.wait()?;
    Ok(())
}
