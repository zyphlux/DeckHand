mod support;
use deckhand_core::{
    frame,
    model::{Command, Reply, StateEnvelope},
};
use std::{
    fs::File,
    path::Path,
    sync::mpsc,
    thread,
    time::{Duration, Instant},
};
use support::Host;

fn start(dir: &Path) -> Host {
    Host::start(
        Path::new(env!("CARGO_BIN_EXE_deckhand-host")),
        &format!(".{}", uuid::Uuid::new_v4()),
        dir,
        &["--simulate"],
    )
    .unwrap()
}
fn subscribe(host: &Host) -> (File, String, StateEnvelope) {
    let mut pipe = host.connect().unwrap();
    let c = Command::new("state.subscribe");
    frame::write(&mut pipe, &c).unwrap();
    let r: Reply = frame::read(&mut pipe).unwrap();
    assert_eq!(r.id, c.id);
    assert!(r.success && r.code == "OK");
    (pipe, c.id, r.state.unwrap())
}
fn write(host: &Host, value: f64) -> StateEnvelope {
    let mut c = Command::new("audio.volume.set");
    c.value = Some(value);
    host.call(&c).unwrap().state.unwrap()
}
#[test]
fn capacity_disconnect_and_v1() {
    let temp = tempfile::tempdir().unwrap();
    let mut host = start(temp.path());
    let mut clients: Vec<_> = (0..8).map(|_| subscribe(&host)).collect();
    // Even with every subscription occupied, all eight request slots must
    // become available before any of those callers sends a frame.
    let pending: Vec<_> = (0..7).map(|_| host.connect().unwrap()).collect();
    assert_eq!(
        host.call(&Command::new("state.subscribe")).unwrap().code,
        "BUSY"
    );
    drop(pending);
    let expected = write(&host, 61.);
    for (pipe, id, initial) in &mut clients {
        let r: Reply = frame::read(pipe).unwrap();
        assert_eq!(&r.id, id);
        assert!(initial.sequence < expected.sequence);
        assert_eq!(r.state.as_ref(), Some(&expected));
    }
    drop(clients.pop());
    thread::sleep(Duration::from_millis(150));
    let _replacement = subscribe(&host);
    let expected = write(&host, 62.);
    for (pipe, _, _) in &mut clients {
        let r: Reply = frame::read(pipe).unwrap();
        assert_eq!(r.state.as_ref(), Some(&expected));
    }
    assert!(host.call(&Command::new("host.stop")).unwrap().success);
    host.wait().unwrap();
}
#[test]
fn burst_keeps_latest() {
    let temp = tempfile::tempdir().unwrap();
    let mut host = start(temp.path());
    let (mut pipe, _, initial) = subscribe(&host);
    assert_eq!(initial.devices.audio.volume, 0.3);
    let (tx, rx) = mpsc::channel();
    let reader = thread::spawn(move || {
        while let Ok(r) = frame::read::<Reply>(&mut pipe) {
            tx.send((Instant::now(), r.state.unwrap())).unwrap();
        }
    });
    let mut version = Command::new("state.subscribe");
    version.version = 2;
    assert_eq!(host.call(&version).unwrap().code, "VERSION_MISMATCH");
    assert!(host.call(&Command::new("state.get")).unwrap().success);
    assert!(rx.recv_timeout(Duration::from_millis(130)).is_err());
    write(&host, 40.);
    let (first, _) = rx.recv_timeout(Duration::from_secs(3)).unwrap();
    let mut last = None;
    for i in 41..=55 {
        last = Some(write(&host, i as f64));
    }
    let (second, push) = rx.recv_timeout(Duration::from_secs(3)).unwrap();
    assert!(second.duration_since(first) >= Duration::from_millis(90));
    assert_eq!(Some(push), last);
    assert!(rx.recv_timeout(Duration::from_millis(150)).is_err());
    host.call(&Command::new("host.stop")).unwrap();
    host.wait().unwrap();
    reader.join().unwrap();
}

#[test]
fn blocked_writer_releases_its_slot() {
    let temp = tempfile::tempdir().unwrap();
    let mut host = start(temp.path());
    let _stalled = subscribe(&host);
    let (mut healthy, _, _) = subscribe(&host);
    // Fill the 4 KiB output buffer while continuing to drain the healthy stream.
    for n in 1..=10 {
        let expected = write(&host, n as f64);
        let reply: Reply = frame::read(&mut healthy).unwrap();
        assert_eq!(reply.state, Some(expected));
    }
    thread::sleep(Duration::from_millis(2200));
    let _others: Vec<_> = (0..7).map(|_| subscribe(&host)).collect();
    host.call(&Command::new("host.stop")).unwrap();
    host.wait().unwrap();
}

#[test]
fn app_volume_push() {
    let temp = tempfile::tempdir().unwrap();
    let mut host = start(temp.path());
    let (mut pipe, id, first) = subscribe(&host);
    let mut c = Command::new("audio.app.volume.set");
    c.resource_id = Some(first.devices.apps[0].id.clone());
    c.value = Some(42.);
    let expected = host.call(&c).unwrap().state.unwrap();
    assert_eq!(expected.devices.apps[0].volume, 42.);
    let reply: Reply = frame::read(&mut pipe).unwrap();
    assert_eq!(reply.id, id);
    assert_eq!(reply.state, Some(expected));
    host.call(&Command::new("host.stop")).unwrap();
    host.wait().unwrap();
}
