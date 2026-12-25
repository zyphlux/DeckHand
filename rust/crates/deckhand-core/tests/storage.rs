use deckhand_core::{
    command::DeviceAdapter, deck::*, model::*, settings::*, sim::SimulatedAdapter,
};
use std::fs;
use tempfile::tempdir;

#[test]
fn default_and_generated_decks() {
    let p = create_default();
    validate(&p).unwrap();
    assert_eq!(
        p.pages.iter().map(|p| p.position).collect::<Vec<_>>(),
        [0, 1, 2]
    );
    let restored: DeckProfile = serde_json::from_slice(&serde_json::to_vec(&p).unwrap()).unwrap();
    validate(&restored).unwrap();
    assert!(restored.pages.iter().all(|p| p.columns.is_none()));
    let state = SimulatedAdapter::default().read().unwrap();
    let generated = create_from_devices(&state);
    validate(&generated).unwrap();
    for deck in [&p, &generated] {
        assert_eq!(
            deck.pages
                .iter()
                .map(|p| p.name.as_str())
                .collect::<Vec<_>>(),
            ["主页", "混音", "托盘"]
        );
        for page in &deck.pages {
            assert!(page.widgets.iter().all(|w| w.title.is_empty()));
        }
    }
    let widgets = &generated.pages[0].widgets;
    assert!(widgets.iter().any(|w| w.kind == "output-volume"));
    for kind in ["display-brightness", "hdr"] {
        assert!(
            widgets
                .iter()
                .any(|w| w.kind == kind && w.target.as_deref() == Some("demo-display"))
        );
    }
    assert_eq!(default_size("display-sdr", 8), (4, 1));
    assert_eq!(widgets.last().unwrap().height, 1);
}

#[test]
fn immutable_edits_and_grid_bounds() {
    let p = create_default();
    let home = &p.pages[0];
    let w = &home.widgets[0];
    assert_eq!(find_space(home, 4, 2, 2).unwrap(), Some((2, 4)));
    let moved = update_widget(&p, &home.id, DeckWidget { y: 5, ..w.clone() }).unwrap();
    assert_eq!(p.pages[0].widgets[0].y, 0);
    assert!(
        moved.pages[0]
            .widgets
            .iter()
            .any(|a| a.id == w.id && a.y == 5)
    );
    assert_eq!(
        remove_widget(&moved, &home.id, &w.id).unwrap().pages[0]
            .widgets
            .len(),
        5
    );
    for (x, width) in [(3, 2), (i32::MAX, i32::MAX)] {
        assert!(
            update_widget(
                &p,
                &home.id,
                DeckWidget {
                    x,
                    width,
                    ..w.clone()
                }
            )
            .is_err()
        );
    }
    let mut wide = p.clone();
    wide.pages[0].columns = Some(8);
    let shifted = update_widget(
        &wide,
        &home.id,
        DeckWidget {
            x: 4,
            ..home.widgets[1].clone()
        },
    )
    .unwrap();
    assert_eq!(shifted.pages[0].widgets.last().unwrap().x, 4);
    wide.pages[0].columns = Some(1);
    assert!(validate(&wide).is_err());
    assert!(
        validate(&DeckProfile {
            columns: 2,
            ..p.clone()
        })
        .is_err()
    );
    assert!(
        validate(&DeckProfile {
            home_page_id: uuid::Uuid::new_v4().to_string(),
            ..p.clone()
        })
        .is_err()
    );
    wide.pages[0].columns = None;
    wide.pages[1].position = 0;
    assert!(validate(&wide).is_err());
}

#[test]
fn deck_restore_and_preserve_corruption() {
    let dir = tempdir().unwrap();
    let mut store = DeckStore::new(dir.path());
    let p = store.load();
    assert!(!store.has_saved_file());
    let mut custom = update_widget(
        &p,
        &p.home_page_id,
        DeckWidget {
            y: 5,
            ..p.pages[0].widgets[0].clone()
        },
    )
    .unwrap();
    custom.home_page_id = p.pages[1].id.clone();
    store.save(&custom).unwrap();
    assert!(store.has_saved_file());
    assert_eq!(DeckStore::new(dir.path()).load(), custom);
    let path = dir.path().join("deck.json");
    fs::write(&path, "broken").unwrap();
    let mut broken = DeckStore::new(dir.path());
    broken.load();
    assert!(broken.load_error().is_some());
    assert!(broken.save(&p).is_err());
    assert_eq!(fs::read_to_string(path).unwrap(), "broken");
}

#[test]
fn window_defaults_validation_and_isolation() {
    let dir = tempdir().unwrap();
    let store = |key| ConfigurationStore::new(dir.path(), key);
    let mut main = store("main");
    let mut audio = store("page-1");
    let mut display = store("page-2");
    let layout = |width, height, page| WindowSettings {
        width,
        height,
        page,
        ..Default::default()
    };
    let custom = layout(480., 800., 2);
    assert_eq!(main.load(Some(custom.clone())), custom);
    main.save(&custom).unwrap();
    assert_eq!(main.load(None), custom);
    assert!(main.save(&layout(f64::NAN, 800., 2)).is_err());
    main.save(&WindowSettings::default()).unwrap();
    audio.save(&layout(400., 900., 1)).unwrap();
    display.save(&layout(800., 400., 2)).unwrap();
    assert_eq!(
        (
            main.load(None).width,
            audio.load(None).width,
            display.load(None).width
        ),
        (720., 400., 800.)
    );
    assert_eq!(store("page-1").load(None).height, 900.);
    for (file, s) in [
        ("window-page-2.json", &mut display),
        ("window.json", &mut main),
    ] {
        let path = dir.path().join(file);
        fs::write(&path, "invalid").unwrap();
        assert!(s.load_error().is_none());
        assert_eq!(s.load(None), WindowSettings::default());
        assert!(s.load_error().is_some());
        assert!(s.save(&custom).is_err());
        assert_eq!(fs::read_to_string(path).unwrap(), "invalid");
    }
    assert_eq!(audio.load(None).page, 1);
    assert!(store("../escape").save(&custom).is_err());
}

#[test]
fn migration_is_once_and_json_only() {
    let dir = tempdir().unwrap();
    let old = dir.path().join("DeskControl");
    let target = dir.path().join("DeckHand");
    assert_eq!(migrate_legacy_data(&target), target);
    assert!(!target.exists());
    fs::create_dir(&old).unwrap();
    fs::write(old.join("deck.json"), "v1").unwrap();
    fs::write(old.join("host.log"), "log").unwrap();
    migrate_legacy_data(&target);
    let file = target.join("deck.json");
    assert_eq!(fs::read_to_string(&file).unwrap(), "v1");
    assert!(!target.join("host.log").exists());
    assert!(old.join("deck.json").exists());
    fs::write(&file, "v2").unwrap();
    migrate_legacy_data(&target);
    assert_eq!(fs::read_to_string(file).unwrap(), "v2");
    assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 2);
}
