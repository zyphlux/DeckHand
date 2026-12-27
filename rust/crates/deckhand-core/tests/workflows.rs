use deckhand_core::{command::*, model::*, sim::SimulatedAdapter, workflow::*};
use std::{
    fs,
    sync::{
        Arc,
        atomic::{AtomicUsize, Ordering::SeqCst},
    },
};
use tempfile::tempdir;
use uuid::Uuid;

fn action() -> SavedAction {
    SavedAction {
        id: Uuid::new_v4().to_string(),
        name: "测试快捷方式".into(),
        target: "https://example.com".into(),
        shortcut: None,
    }
}
fn scene(target: &str, volume: f64, brightness: f64) -> SavedScene {
    SavedScene {
        id: Uuid::new_v4().to_string(),
        name: "测试场景".into(),
        steps: vec![
            SceneStep {
                r#type: "audio.volume.set".into(),
                resource_id: None,
                value: Some(volume),
            },
            SceneStep {
                r#type: "display.brightness.set".into(),
                resource_id: Some("demo-display".into()),
                value: Some(brightness),
            },
            SceneStep {
                r#type: "action.run".into(),
                resource_id: Some(target.into()),
                value: None,
            },
        ],
    }
}
fn save(s: SavedScene) -> Command {
    Command {
        scene: Some(s),
        ..Command::new("scene.save")
    }
}
fn target(t: &str, id: &str) -> Command {
    Command {
        resource_id: Some(id.into()),
        ..Command::new(t)
    }
}
#[test]
fn save_run_replay_restore_and_delete() {
    let dir = tempdir().unwrap();
    let launches = Arc::new(AtomicUsize::new(0));
    let count = launches.clone();
    let sim = SimulatedAdapter::default();
    let writes = sim.write_counter();
    let service = CommandService::new(WorkflowAdapter::new(sim, dir.path(), move |_| {
        assert_eq!(writes.load(SeqCst), 2);
        count.fetch_add(1, SeqCst);
        Ok(())
    }));
    let a = action();
    let reply = service.handle(&Command {
        action: Some(a.clone()),
        ..Command::new("action.save")
    });
    assert!(reply.success);
    assert_eq!(
        reply.state.unwrap().devices.actions,
        std::slice::from_ref(&a)
    );
    let s = scene(&a.id, 42., 60.);
    assert!(service.handle(&save(s.clone())).success);
    let run = target("scene.run", &s.id);
    let r = service.handle(&run);
    assert!(r.success);
    assert_eq!(r.value, Some(3.));
    assert_eq!(launches.load(SeqCst), 1);
    assert_eq!(service.handle(&run), r);
    assert_eq!(launches.load(SeqCst), 1);
    let restored = WorkflowAdapter::new(SimulatedAdapter::default(), dir.path(), |_| Ok(()))
        .read()
        .unwrap();
    assert_eq!((restored.scenes.len(), restored.actions.len()), (1, 1));
    let mut invalid = s.clone();
    invalid.steps[0].r#type = "host.stop".into();
    assert!(!service.handle(&save(invalid)).success);
    let mut failing = scene("missing", 20., 1.);
    failing.steps.swap(1, 2);
    assert!(service.handle(&save(failing.clone())).success);
    let failed = service.handle(&target("scene.run", &failing.id));
    assert!(!failed.success && failed.message.contains("1/3"));
    let state = service
        .handle(&Command::new("state.get"))
        .state
        .unwrap()
        .devices;
    assert_eq!(state.audio.volume, 0.2);
    assert_eq!(state.displays[0].current, 60);
    assert!(
        service
            .handle(&target("action.delete", &a.id))
            .state
            .unwrap()
            .devices
            .actions
            .is_empty()
    );
    assert_eq!(
        service
            .handle(&target("scene.delete", &s.id))
            .state
            .unwrap()
            .devices
            .scenes,
        [failing]
    );
}
#[test]
fn corrupt_workflows_and_metrics_bypass() {
    let dir = tempdir().unwrap();
    let path = dir.path().join("workflows.json");
    fs::write(&path, "broken").unwrap();
    let sim = SimulatedAdapter::default();
    let writes = sim.write_counter();
    let service = CommandService::new(WorkflowAdapter::new(sim, dir.path(), |_| Ok(())));
    let metrics = service.handle(&Command::new("metrics.get"));
    assert!(metrics.state.is_none() && metrics.metrics.unwrap().error.is_some());
    let state = service.handle(&Command::new("state.get")).state.unwrap();
    assert_eq!(state.sequence, 1);
    assert!(state.devices.workflow_error.is_some());
    assert_eq!(
        service.handle(&save(scene("missing", 1., 2.))).code,
        "UNKNOWN"
    );
    assert_eq!(fs::read_to_string(path).unwrap(), "broken");
    assert_eq!(writes.load(SeqCst), 0);
}
#[test]
fn shortcut_parser_and_action_targets() {
    assert_eq!(parse_shortcut("Ctrl+Shift+S").unwrap(), [0x11, 0x10, 0x53]);
    for bad in ["Ctrl+Ctrl+S", "A+B", "Alt", "F25"] {
        assert!(parse_shortcut(bad).is_err())
    }
    let mut a = action();
    a.shortcut = Some("Ctrl+S".into());
    assert!(validate_action(&a).is_err());
    a.target = r"C:\Apps\demo.EXE".into();
    validate_action(&a).unwrap();
    a.target = "demo.exe".into();
    assert!(validate_action(&a).is_err());
    a.shortcut = None;
    for bad in [
        "file:demo",
        "https://",
        "ftp://example.com",
        "relative/path",
    ] {
        a.target = bad.into();
        assert!(validate_action(&a).is_err())
    }
}
#[test]
fn scene_limits_and_resources() {
    let mut s = scene("missing", 101., 2.);
    assert!(validate_scene(&s).is_err());
    s.steps[0].value = Some(0.);
    s.steps[1].resource_id = None;
    assert!(validate_scene(&s).is_err());
    s.steps = vec![s.steps[0].clone(); 13];
    assert!(validate_scene(&s).is_err());
    s.steps.pop();
    validate_scene(&s).unwrap();
    s.steps.clear();
    assert!(validate_scene(&s).is_err());
}

#[test]
fn scene_steps_survive_save_read_and_rename_verbatim() {
    let dir = tempdir().unwrap();
    let service = CommandService::new(WorkflowAdapter::new(
        SimulatedAdapter::default(),
        dir.path(),
        |_| panic!("save must not launch"),
    ));
    let a = action();
    let mut s = scene(&a.id, 42.5, 60.);
    assert!(
        service
            .handle(&Command {
                action: Some(a),
                ..Command::new("action.save")
            })
            .success
    );
    let repeated = s.steps[2].clone();
    s.steps.insert(1, repeated.clone());
    s.steps.push(repeated);
    s.steps.insert(
        3,
        SceneStep {
            r#type: "action.run".into(),
            resource_id: Some(Uuid::new_v4().to_string()),
            value: None,
        },
    );
    let expected = serde_json::to_vec(&s.steps).unwrap();
    for name in ["Evening", "Night"] {
        s.name = name.into();
        assert!(service.handle(&save(s)).success);
        let state = service.handle(&Command::new("state.get")).state.unwrap();
        assert_eq!(state.devices.scenes.len(), 1);
        s = state.devices.scenes[0].clone();
        assert_eq!(s.name, name);
        assert_eq!(serde_json::to_vec(&s.steps).unwrap(), expected);
    }
}

#[test]
fn picker_actions_are_launch_only() {
    let mut a = action();
    for target in [r"shell:AppsFolder\Example!App", "ms-settings:sound"] {
        a.target = target.into();
        a.shortcut = None;
        assert!(validate_action(&a).is_ok());
        a.shortcut = Some("Ctrl+Q".into());
        assert!(validate_action(&a).is_err());
    }
    a.shortcut = None;
    for target in [
        r"shell:AppsFolder\..\bad",
        "ms-settings://bad",
        "shell:other",
    ] {
        a.target = target.into();
        assert!(validate_action(&a).is_err());
    }
}
