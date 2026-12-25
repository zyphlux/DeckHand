use deckhand_core::{
    command::{CommandService, validate},
    deck,
    model::Command,
    sim::SimulatedAdapter,
};
use std::sync::atomic::Ordering;

fn cmd(kind: &str, id: Option<&str>, value: Option<f64>) -> Command {
    let mut c = Command::new(kind);
    c.resource_id = id.map(str::to_owned);
    c.value = value;
    c
}
#[test]
fn arguments() {
    for kind in [
        "media.next",
        "media.previous",
        "media.playpause",
        "system.lock",
        "system.display.off",
    ] {
        assert!(validate(&cmd(kind, None, None)).is_ok());
        assert!(validate(&cmd(kind, Some("x"), None)).is_err());
        assert!(validate(&cmd(kind, None, Some(0.))).is_err());
    }
    for kind in [
        "audio.app.volume.set",
        "audio.app.mute.set",
        "display.hdr.set",
        "system.awake.set",
    ] {
        let target = (kind != "system.awake.set").then_some("x");
        let max = if kind == "audio.app.volume.set" {
            100.
        } else {
            1.
        };
        for v in [0., max] {
            assert!(validate(&cmd(kind, target, Some(v))).is_ok());
        }
        for v in [None, Some(-1.), Some(max + 1.), Some(f64::NAN)] {
            assert!(validate(&cmd(kind, target, v)).is_err())
        }
        if max == 1. {
            assert!(validate(&cmd(kind, target, Some(0.5))).is_err())
        }
        for id in [
            Some(" "),
            Some(&"a".repeat(2049)[..]),
            target.is_none().then_some("x"),
        ] {
            assert!(validate(&cmd(kind, id, Some(1.))).is_err())
        }
    }
    for id in ["efficiency", "balanced", "performance"] {
        assert!(validate(&cmd("power.mode.set", Some(id), None)).is_ok());
        assert!(validate(&cmd("power.mode.set", Some(id), Some(1.))).is_err());
    }
    for id in [None, Some("Performance"), Some(""), Some("fast")] {
        assert!(validate(&cmd("power.mode.set", id, None)).is_err());
    }
}

#[test]
fn launch_allowlist() {
    let launch = |s: &str| validate(&cmd("launch.run", Some(s), None)).is_ok();
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("测试 file.txt");
    assert!(!launch(file.to_str().unwrap()));
    std::fs::write(&file, "").unwrap();
    assert!(launch(file.to_str().unwrap()));
    for target in [
        "https://example.org/path?q=ok",
        "HTTP://localhost",
        "ms-settings:",
        "ms-settings:display",
        r"shell:AppsFolder\Microsoft.WindowsCalculator_8wekyb3d8bbwe!App",
        r"shell:appsfolder\{1AC14E77-02E7-4E5D-B744-2EB1AE5198B7}\notepad.exe",
        r"shell:AppsFolder\C:\Program Files\App Name\app.exe",
        &format!("https://a/{}", "a".repeat(2038)),
    ] {
        assert!(launch(target), "{target}")
    }
    for s in [
        "",
        " ",
        "cmd.exe",
        r"C:relative",
        r".\a.exe",
        r"\\.\NUL",
        r"\\?\GLOBALROOT\Device",
        "file:///C:/a",
        "javascript:alert(1)",
        "shell:appsFolder",
        r"shell:AppsFolder\",
        r"shell:AppsFolder\ x",
        r"shell:AppsFolder\..\x",
        r"shell:AppsFolder\a|b",
        r#"shell:AppsFolder\a" -arg"#,
        r"shell:Startup\x",
        "data:text/plain,x",
        "ftp://a",
        "https:foo",
        "https:///a",
        "https://",
        "http://:123",
        "http://a:abc",
        r"https:\\evil",
        "ms-settings://x",
        " https://a",
        "https://a\n",
        "https://a\u{0}b",
        "ms-settings:a\u{7f}",
        "https://x\" -arg",
        &format!("https://a/{}", "a".repeat(2039)),
    ] {
        assert!(!launch(s), "{s:?}")
    }
    assert!(validate(&cmd("launch.run", None, None)).is_err());
    assert!(validate(&cmd("launch.run", Some("https://a"), Some(1.))).is_err());
}
#[test]
fn sim_writes() {
    let sim = SimulatedAdapter::default();
    let count = sim.write_counter();
    let service = CommandService::new(sim);
    let run = |kind, id, value| {
        let reply = service.handle(&cmd(kind, id, value));
        assert!(reply.success, "{reply:?}");
        reply.state.unwrap().devices
    };
    let first = run("state.get", None, None);
    assert_eq!(first.apps.len(), 3);
    let id = Some(first.apps[0].id.as_str());
    assert_eq!(
        run("audio.app.volume.set", id, Some(33.)).apps[0].volume,
        33.
    );
    assert!(run("audio.app.mute.set", id, Some(1.)).apps[0].muted);
    assert!(!run("media.playpause", None, None).media.unwrap().playing);
    let title = first.media.unwrap().title;
    assert_ne!(run("media.next", None, None).media.unwrap().title, title);
    assert_eq!(
        run("media.previous", None, None).media.unwrap().title,
        title
    );
    assert_eq!(
        run("display.hdr.set", Some("demo-display"), Some(0.)).displays[0]
            .color
            .mode,
        "SDR"
    );
    assert_eq!(
        run("power.mode.set", Some("efficiency"), None)
            .power
            .unwrap()
            .mode,
        "efficiency"
    );
    assert!(run("system.awake.set", None, Some(1.)).keep_awake);
    assert!(!run("system.awake.set", None, Some(0.)).keep_awake);
    run("system.lock", None, None);
    run("system.display.off", None, None);
    run("launch.run", Some("ms-settings:display"), None);
    assert_eq!(count.load(Ordering::SeqCst), 12);
}
#[test]
fn widget_fields() {
    let mut p = deck::create_default();
    p.columns = 8;
    let mut w = p.pages[0].widgets[0].clone();
    w.icon = Some("volume".into());
    w.show_label = Some(false);
    w.show_value = Some(true);
    let valid = |w: &deckhand_core::model::DeckWidget| {
        deck::update_widget(&p, &p.home_page_id, w.clone()).is_ok()
    };
    w.items = Some(vec!["a".repeat(2048); 12]);
    assert!(valid(&w));
    for items in [
        vec!["a".into(); 13],
        vec![" ".into()],
        vec!["a".repeat(2049)],
    ] {
        w.items = Some(items);
        assert!(!valid(&w))
    }
    w.items = Some(vec![]);
    w.kind = "preset".into();
    assert!(!valid(&w));
    for kind in [
        "audio.volume.set",
        "audio.input.volume.set",
        "audio.app.volume.set",
        "display.brightness.set",
        "display.sdrWhiteLevel.set",
    ] {
        w.command = Some(kind.into());
        for v in [0., 100.] {
            w.value = Some(v);
            assert!(valid(&w))
        }
    }
    for v in [None, Some(-0.1), Some(101.)] {
        w.value = v;
        assert!(!valid(&w))
    }
    w.value = Some(30.);
    w.command = Some("launch.run".into());
    assert!(!valid(&w));
    w.kind = "launch".into();
    assert!(!valid(&w));
    w.target = Some("file:///bad".into());
    assert!(!valid(&w));
    w.target = Some("ms-settings:display".into());
    assert!(valid(&w));
    let json = serde_json::to_value(&w).unwrap();
    for key in [
        "Icon",
        "ShowLabel",
        "ShowValue",
        "Items",
        "Command",
        "Value",
    ] {
        assert!(json.get(key).is_some());
    }
    assert_eq!(deck::default_size("app-volume", 3), (3, 1));
    assert_eq!(deck::default_size("lock", 8), (1, 1));
    p.columns = 9;
    assert!(deck::validate(&p).is_err());
}

#[test]
fn first_run_layout_and_wire_names() {
    let service = CommandService::new(SimulatedAdapter::default());
    let mut state = service.observe().unwrap().devices;
    let mut second = state.displays[0].clone();
    second.id = "second".into();
    second.hdr_supported = false;
    state.displays.insert(0, second);
    state.bluetooth.push(deckhand_core::model::BluetoothItem {
        id: "bt".into(),
        name: "测试".into(),
    });
    let deck = deck::create_from_devices(&state);
    deck::validate(&deck).unwrap();
    let home = &deck.pages[0];
    assert_eq!(home.name, "主页");
    assert_eq!(deck.pages[1].name, "混音");
    assert_eq!(deck.pages[1].widgets[0].kind, "mixer");
    assert_eq!(
        home.widgets
            .iter()
            .map(|w| w.kind.as_str())
            .collect::<Vec<_>>(),
        [
            "output-volume",
            "input-volume",
            "output-picker",
            "media",
            "display-brightness",
            "display-brightness",
            "keep-awake",
            "lock",
            "hdr",
            "bluetooth"
        ]
    );
    for (i, w) in home.widgets[6..].iter().enumerate() {
        assert_eq!((w.x, w.y, w.width, w.height), (i as i32, 6, 1, 1))
    }
    assert_eq!(home.widgets[8].target.as_deref(), Some("demo-display"));
    assert_eq!(home.widgets[9].target.as_deref(), Some("bt"));
    let json = serde_json::to_value(state).unwrap();
    for (obj, keys) in [
        (
            &json["Apps"][0],
            &["Id", "Name", "ProcessName", "Volume", "Muted"][..],
        ),
        (
            &json["Media"],
            &[
                "Title",
                "Artist",
                "App",
                "Playing",
                "CanPrevious",
                "CanNext",
            ],
        ),
        (&json["Power"], &["Mode", "OnBattery"]),
    ] {
        assert_eq!(obj.as_object().unwrap().len(), keys.len());
        for key in keys {
            assert!(obj.get(*key).is_some())
        }
    }
    assert_eq!(json["KeepAwake"], false);
    assert_eq!(json["Displays"][1]["HdrSupported"], true);
}

#[test]
fn auto_accent_is_valid_and_default_for_new_decks() {
    let mut p = deckhand_core::deck::create_default();
    assert!(
        p.pages
            .iter()
            .flat_map(|pg| &pg.widgets)
            .all(|w| w.accent == "auto")
    );
    deckhand_core::deck::validate(&p).unwrap();
    // A legacy explicit accent still validates; an unknown one does not.
    let w = p
        .pages
        .iter_mut()
        .flat_map(|pg| &mut pg.widgets)
        .next()
        .unwrap();
    w.accent = "mint".into();
    deckhand_core::deck::validate(&p).unwrap();
    let w = p
        .pages
        .iter_mut()
        .flat_map(|pg| &mut pg.widgets)
        .next()
        .unwrap();
    w.accent = "pink".into();
    assert!(deckhand_core::deck::validate(&p).is_err());
}

#[test]
fn flyout_page_is_optional_and_must_exist() {
    let mut p = deckhand_core::deck::create_default();
    let tray = p
        .flyout_page_id
        .clone()
        .expect("default deck has a tray page");
    assert!(
        p.pages
            .iter()
            .any(|pg| pg.id == tray && pg.widgets.len() == 4)
    );
    deckhand_core::deck::validate(&p).unwrap();
    p.flyout_page_id = None;
    deckhand_core::deck::validate(&p).unwrap();
    // Absent field: not serialized, so legacy files round-trip unchanged.
    assert!(!serde_json::to_string(&p).unwrap().contains("FlyoutPageId"));
    p.flyout_page_id = Some(uuid::Uuid::new_v4().to_string());
    assert!(deckhand_core::deck::validate(&p).is_err());
}
