mod support;
use deckhand_core::{
    frame,
    model::{Command, Reply},
};
use std::{
    io::{Read, Write},
    path::Path,
};
use support::Host;

#[test]
fn simulated_host() {
    let temp = tempfile::tempdir().unwrap();
    let dir = temp.path().join("DeckHand");
    let legacy = temp.path().join("DeskControl");
    std::fs::create_dir(&legacy).unwrap();
    std::fs::write(legacy.join("workflows.json"),
        r#"{"Version":1,"Actions":[{"Id":"06000000-0000-0000-0000-000000000001","Name":"Example","Target":"https://example.com"}],"Scenes":[]}"#).unwrap();
    let suffix = format!(".{}", uuid::Uuid::new_v4());
    let exe = Path::new(env!("CARGO_BIN_EXE_deckhand-host"));
    let mut host = Host::start(exe, &suffix, &dir, &["--simulate"]).unwrap();
    assert!(host.call(&Command::new("host.ping")).unwrap().success);
    let check = std::process::Command::new("powershell.exe")
        .args([
            "-NoProfile",
            "-NonInteractive",
            "-Command",
            include_str!("support/compat.ps1"),
        ])
        .env("DECKHAND_TEST_INSTANCE", &suffix)
        .output()
        .unwrap();
    assert!(
        check.status.success(),
        "{}",
        String::from_utf8_lossy(&check.stderr)
    );
    Host::start(exe, &suffix, &dir, &["--host", "--simulate"])
        .unwrap()
        .wait()
        .unwrap();
    let state = host
        .call(&Command::new("state.get"))
        .unwrap()
        .state
        .unwrap();
    assert_eq!(state.devices.audio.devices[0].id, "demo-audio");
    assert_eq!(state.devices.actions[0].name, "Example");
    assert!(state.devices.workflow_error.is_none());
    assert!(dir.join("workflows.json").is_file() && legacy.join("workflows.json").is_file());
    let mut write = Command::new("audio.volume.set");
    write.value = Some(57.);
    let reply = host.call(&write).unwrap();
    assert_eq!(reply.value, Some(57.));
    assert_eq!(reply.state.as_ref().unwrap().devices.audio.volume, 0.57);
    assert_eq!(host.call(&write).unwrap(), reply);
    write.value = Some(58.);
    assert_eq!(host.call(&write).unwrap().code, "ID_CONFLICT");
    let log = std::fs::read_to_string(dir.join("host.log")).unwrap();
    assert_eq!(log.matches(&write.id).count(), 1);

    for data in [b"\x01\0\0\0{".as_slice(), b"\xff\xff\xff\xff", b"\0\0\0\0"] {
        let mut file = host.connect().unwrap();
        file.write_all(data).unwrap();
        assert!(matches!(file.read(&mut [0]), Ok(0) | Err(_)));
    }
    let mut clients: Vec<_> = (0..8)
        .map(|_| (host.connect().unwrap(), Command::new("state.get")))
        .collect();
    for (pipe, c) in &mut clients {
        frame::write(pipe, c).unwrap();
    }
    for (pipe, c) in clients {
        let r: Reply = frame::read(pipe).unwrap();
        assert_eq!(r.id, c.id);
        assert_eq!(r.state.unwrap().devices.audio.volume, 0.57);
    }
    let mut stalled = host.connect().unwrap();
    stalled.write_all(&[1]).unwrap();
    assert!(host.call(&Command::new("host.stop")).unwrap().success);
    host.wait().unwrap();
}
