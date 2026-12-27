use deckhand_core::{
    command::{CommandService, Subsystem},
    deck,
    model::*,
    sim::SimulatedAdapter,
    workflow::WorkflowAdapter,
};
use std::{
    sync::atomic::{AtomicUsize, Ordering::SeqCst},
    thread,
    time::{Duration, Instant},
};

fn audio() -> Command {
    Command {
        value: Some(44.),
        ..Command::new("audio.volume.set")
    }
}
fn display() -> Command {
    Command {
        resource_id: Some("demo-display".into()),
        value: Some(72.),
        ..Command::new("display.brightness.set")
    }
}
fn wait_for_write(writes: &AtomicUsize) {
    let start = Instant::now();
    while writes.load(SeqCst) == 0 {
        assert!(start.elapsed() < Duration::from_secs(2));
        thread::yield_now();
    }
}

#[test]
fn slow_display_does_not_block_volume_or_push_but_times_out_another_display_write() {
    let sim = SimulatedAdapter::default().with_latency(Subsystem::Display, Duration::from_secs(3));
    let writes = sim.write_counter();
    let dir = tempfile::tempdir().unwrap();
    let service = CommandService::new(WorkflowAdapter::new(sim, dir.path(), |_| Ok(())));
    let id = uuid::Uuid::new_v4().to_string();
    let scene = SavedScene {
        id: id.clone(),
        name: "admission".into(),
        steps: vec![step(audio()), step(display())],
    };
    assert!(
        service
            .handle(&Command {
                scene: Some(scene),
                ..Command::new("scene.save")
            })
            .success
    );
    let run = Command {
        resource_id: Some(id),
        ..Command::new("scene.run")
    };
    thread::scope(|scope| {
        let first = scope.spawn(|| service.handle(&display()));
        wait_for_write(&writes);
        let start = Instant::now();
        let volume = service.handle(&audio());
        assert!(volume.success);
        let observed = service.observe().unwrap();
        assert!(start.elapsed() < Duration::from_millis(750));
        assert_eq!(observed.devices.audio.volume, 0.44);
        assert_eq!(observed.devices.displays[0].current, 50);
        let start = Instant::now();
        // No first (audio) step may execute if the later display step cannot be admitted.
        let scene = scope.spawn(|| service.handle(&run));
        let second = service.handle(&display());
        assert_eq!(second.code, "BUSY");
        assert_eq!(second.message, "主机忙，请稍后重试");
        assert!(start.elapsed() >= Duration::from_secs(2));
        assert!(start.elapsed() < Duration::from_millis(2750));
        assert_eq!(scene.join().unwrap().code, "BUSY");
        let state = first.join().unwrap().state.unwrap();
        assert!(state.sequence > observed.sequence);
        assert_eq!(state.devices.audio.volume, 0.44);
        assert_eq!(state.devices.displays[0].current, 72);
        assert_eq!(writes.load(SeqCst), 2);
    });
}

#[test]
fn in_flight_id_is_reserved_across_subsystems() {
    let sim =
        SimulatedAdapter::default().with_latency(Subsystem::Display, Duration::from_millis(250));
    let writes = sim.write_counter();
    let service = CommandService::new(sim);
    let c = display();
    thread::scope(|scope| {
        let first = scope.spawn(|| service.handle(&c));
        wait_for_write(&writes);
        let conflict = Command {
            id: c.id.clone(),
            ..audio()
        };
        assert_eq!(service.handle(&conflict).code, "ID_CONFLICT");
        let duplicate = service.handle(&c);
        assert!(duplicate.success);
        assert_eq!(first.join().unwrap(), duplicate);
        assert_eq!(writes.load(SeqCst), 1);
    });
}

fn step(c: Command) -> SceneStep {
    SceneStep {
        r#type: c.r#type,
        resource_id: c.resource_id,
        value: c.value,
    }
}
#[test]
fn failed_middle_step_reports_committed_state_and_count() {
    let dir = tempfile::tempdir().unwrap();
    let service = CommandService::new(WorkflowAdapter::new(
        SimulatedAdapter::default(),
        dir.path(),
        |_| Ok(()),
    ));
    let id = uuid::Uuid::new_v4().to_string();
    let scene = SavedScene {
        id: id.clone(),
        name: "test".into(),
        steps: vec![
            step(audio()),
            step(Command {
                resource_id: Some("missing".into()),
                ..Command::new("action.run")
            }),
            step(display()),
        ],
    };
    assert!(
        service
            .handle(&Command {
                scene: Some(scene),
                ..Command::new("scene.save")
            })
            .success
    );
    let run = Command {
        resource_id: Some(id),
        ..Command::new("scene.run")
    };
    let reply = service.handle(&run);
    assert!(!reply.success);
    assert_eq!(reply.code, "UNKNOWN");
    assert!(reply.message.contains("1/3"));
    assert_eq!(reply.value, Some(1.));
    assert_eq!(reply, service.handle(&run));
    let state = reply.state.unwrap();
    assert_eq!(state.devices.audio.volume, 0.44);
    assert_eq!(state.devices.displays[0].current, 50);
}

#[test]
fn unsupported_displays_do_not_consume_brightness_rows() {
    let mut state = CommandService::new(SimulatedAdapter::default())
        .observe()
        .unwrap()
        .devices;
    let mut unsupported = state.displays[0].clone();
    unsupported.brightness_supported = false;
    unsupported.id = "unsupported".into();
    state.displays.splice(0..0, vec![unsupported; 24]);
    let profile = deck::create_from_devices(&state);
    let targets: Vec<_> = profile.pages[0]
        .widgets
        .iter()
        .filter(|w| w.kind == "display-brightness")
        .map(|w| w.target.as_deref())
        .collect();
    assert_eq!(targets, [Some("demo-display")]);
}
