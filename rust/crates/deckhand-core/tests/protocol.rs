use deckhand_core::{Error, Result, command::*, frame, model::*, sim::SimulatedAdapter};
use std::{
    sync::{
        Arc,
        atomic::{AtomicUsize, Ordering::SeqCst},
        mpsc,
    },
    thread,
    time::{Duration, Instant},
};

fn cmd(t: &str, id: Option<&str>, value: Option<f64>) -> Command {
    Command {
        resource_id: id.map(String::from),
        value,
        ..Command::new(t)
    }
}

#[test]
fn concurrent_duplicate_and_sequence() {
    let sim = SimulatedAdapter::default();
    let writes = sim.write_counter();
    let service = CommandService::new(sim);
    let mut c = cmd("display.brightness.set", Some("demo-display"), Some(62.));
    let first = thread::scope(|scope| {
        let other = scope.spawn(|| service.handle(&c));
        let first = service.handle(&c);
        assert_eq!(first, other.join().unwrap());
        first.state.unwrap()
    });
    assert_eq!(writes.load(SeqCst), 1);
    assert_eq!(first.devices.displays[0].current, 62);
    c.value = Some(20.);
    assert_eq!(service.handle(&c).code, "ID_CONFLICT");
    c.value = None;
    assert_eq!(service.handle(&c).code, "INVALID_ARGUMENT");
    let next = service.handle(&Command::new("state.get")).state.unwrap();
    assert_eq!(next.sequence, first.sequence + 1);
    assert_eq!(first.epoch, next.epoch);
    assert_eq!(first.epoch.len(), 32);
    assert_eq!(writes.load(SeqCst), 1);
}

#[test]
fn validation_precedes_writes() {
    let sim = SimulatedAdapter::default();
    let writes = sim.write_counter();
    let service = CommandService::new(sim);
    let mut bad = Command::new("shell.exec");
    assert_eq!(service.handle(&bad).code, "NOT_SUPPORTED");
    bad.id.clear();
    assert_eq!(service.handle(&bad).code, "INVALID_ARGUMENT");
    bad.version = 2;
    assert_eq!(service.handle(&bad).code, "VERSION_MISMATCH");
    for c in [
        cmd("audio.volume.set", None, Some(101.)),
        cmd("audio.input.volume.set", None, Some(f64::NAN)),
        cmd("display.brightness.set", None, Some(30.)),
        cmd("audio.input.mute.set", None, Some(2.)),
        cmd("audio.commsync.set", Some("speakers"), Some(1.)),
        cmd("audio.commsync.set", Some("output"), Some(2.)),
        cmd("audio.commsync.set", Some("input"), None),
        cmd("action.run", Some(&"😀".repeat(1025)), None),
    ] {
        assert_eq!(service.handle(&c).code, "INVALID_ARGUMENT")
    }
    assert_eq!(writes.load(SeqCst), 0);
}

#[test]
fn fifo_eviction_and_new_epoch() {
    let sim = SimulatedAdapter::default();
    let writes = sim.write_counter();
    let service = CommandService::new(sim);
    let c = cmd("audio.volume.set", None, Some(40.));
    let first = service.handle(&c);
    for _ in 0..255 {
        service.handle(&Command::new("state.get"));
    }
    assert_eq!(service.handle(&c), first);
    service.handle(&Command::new("state.get"));
    assert_eq!(service.handle(&c).state.unwrap().sequence, 258);
    assert_eq!(writes.load(SeqCst), 2);
    let other = CommandService::new(SimulatedAdapter::default()).handle(&c);
    assert_ne!(first.state.unwrap().epoch, other.state.unwrap().epoch);
}

struct TestAdapter {
    sim: SimulatedAdapter,
    block: Option<(mpsc::Sender<()>, mpsc::Receiver<()>)>,
    fail: bool,
}
impl DeviceAdapter for TestAdapter {
    fn read(&mut self) -> Result<DeviceState> {
        if let Some((started, release)) = self.block.take() {
            started.send(()).unwrap();
            release.recv().unwrap();
        }
        if std::mem::take(&mut self.fail) {
            return Err(Error::Device("读取失败".into()));
        }
        self.sim.read()
    }
    fn execute(&mut self, c: &Command) -> Result<Option<f64>> {
        self.sim.execute(c)
    }
}
#[test]
fn unknown_after_write_is_cached() {
    let sim = SimulatedAdapter::default();
    let writes = sim.write_counter();
    let s = CommandService::new(TestAdapter {
        sim,
        block: None,
        fail: true,
    });
    let c = cmd("audio.volume.set", None, Some(75.));
    let r = s.handle(&c);
    assert_eq!(r.code, "UNKNOWN");
    assert_eq!(s.handle(&c), r);
    assert_eq!(writes.load(SeqCst), 1);
    let state = s.handle(&Command::new("state.get")).state.unwrap();
    assert_eq!(state.sequence, 1);
    assert_eq!(state.devices.audio.volume, 0.75);
}
#[test]
fn busy_after_two_seconds_is_not_cached() {
    let (started, ready) = mpsc::channel();
    let (release, wait) = mpsc::channel();
    let s = CommandService::new(TestAdapter {
        sim: SimulatedAdapter::default(),
        block: Some((started, wait)),
        fail: false,
    });
    thread::scope(|scope| {
        scope.spawn(|| s.handle(&Command::new("state.get")));
        ready.recv().unwrap();
        let c = Command::new("state.get");
        let start = Instant::now();
        let r = s.handle(&c);
        release.send(()).unwrap();
        assert_eq!(r.code, "BUSY");
        assert!(start.elapsed() >= Duration::from_secs(2));
        assert!(s.handle(&c).success);
    });
}
#[test]
fn framed_request_and_reply() {
    let c = cmd("display.sdrWhiteLevel.set", Some("demo-display"), Some(25.));
    let mut data = vec![];
    frame::write(&mut data, &c).unwrap();
    assert_eq!(&data[..4], &((data.len() - 4) as i32).to_le_bytes());
    let decoded = frame::read::<Command>(&data[..]).unwrap();
    assert_eq!(decoded, c);
    let reply = CommandService::new(SimulatedAdapter::default()).handle(&decoded);
    data.clear();
    frame::write(&mut data, &reply).unwrap();
    let remote = frame::read::<Reply>(&data[..]).unwrap();
    assert!(remote.success);
    assert_eq!(
        remote.state.unwrap().devices.displays[0]
            .color
            .sdr_white_nits,
        Some(180.)
    );
}
#[test]
fn frame_limits_and_truncation() {
    for len in [-1, 0, frame::MAXIMUM_BYTES as i32 + 1] {
        assert!(matches!(
            frame::read::<Command>(&len.to_le_bytes()[..]),
            Err(Error::Invalid(_))
        ));
    }
    for data in [
        &[1, 0][..],
        &[2, 0, 0, 0, 1],
        &[1, 0, 0, 0, 255],
        b"\x04\0\0\0null",
    ] {
        assert!(frame::read::<serde_json::Value>(data).is_err())
    }
    let mut buf = vec![];
    let mut s = "a".repeat(frame::MAXIMUM_BYTES - 2);
    frame::write(&mut buf, &s).unwrap();
    assert_eq!(frame::read::<String>(&buf[..]).unwrap(), s);
    s.push('a');
    assert!(frame::write(&mut buf, &s).is_err());
}
#[test]
fn views_reject_late_replies_and_unsubscribe() {
    let service = CommandService::new(SimulatedAdapter::default());
    let mut shared = SharedState::default();
    let a = Arc::new(AtomicUsize::new(0));
    let b = Arc::new(AtomicUsize::new(0));
    let listen = |counter: Arc<AtomicUsize>| {
        move |_: &StateEnvelope| {
            counter.fetch_add(1, SeqCst);
        }
    };
    let key = shared.subscribe(listen(a.clone()));
    shared.subscribe(listen(b.clone()));
    let delayed = service.handle(&Command::new("state.get"));
    let fresh = service.handle(&cmd(
        "display.brightness.set",
        Some("demo-display"),
        Some(73.),
    ));
    shared.apply(&fresh);
    shared.apply(&delayed);
    assert_eq!(shared.current(), fresh.state.as_ref());
    assert_eq!(shared.current().unwrap().devices.displays[0].current, 73);
    assert_eq!((a.load(SeqCst), b.load(SeqCst)), (1, 1));
    shared.unsubscribe(key);
    shared.apply(&service.handle(&Command::new("state.get")));
    assert_eq!((a.load(SeqCst), b.load(SeqCst)), (1, 2));
}
