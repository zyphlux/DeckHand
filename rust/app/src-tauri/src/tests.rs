use super::*;
use std::{fs, time::Duration};
use tauri::async_runtime::block_on;

#[test]
fn ui_settings_payload_resolves_without_persisting_language() {
    let temp = tempfile::tempdir().unwrap();
    let settings = UiSettings {
        theme: Some("light".into()),
        ..Default::default()
    };
    settings.save(temp.path()).unwrap();
    let view = UiSettingsView::from(UiSettings::load(temp.path()));
    assert!(matches!(view.effective_language, "zh-CN" | "en"));
    assert_eq!(
        serde_json::to_value(&view).unwrap(),
        serde_json::json!({
            "Version": 1, "Language": null, "Theme": "light",
            "EffectiveLanguage": view.effective_language
        })
    );
    assert_eq!(UiSettings::load(temp.path()), settings);
}

#[test]
fn deck_round_trip_and_corruption_lock() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("deck.json");
    let deck = Arc::new(Mutex::new(DeckStore::new(dir.path())));
    let profile = deckhand_core::deck::create_default();
    block_on(save(&deck, profile.clone())).unwrap();
    assert_eq!(deck.lock().unwrap().load(), profile);
    fs::write(&file, "{").unwrap();
    assert!(block_on(save(&deck, profile.clone())).is_err());
    assert_eq!(fs::read_to_string(&file).unwrap(), "{");
    fs::remove_file(file).unwrap();
    assert!(block_on(save(&deck, profile)).is_err());
}

#[test]
fn rejects_lifecycle_and_unknown_commands_locally() {
    for kind in ["host.stop", "host.ping", "shell"] {
        let c = Command::new(kind);
        let (_, message) = deckhand_core::command::validate(&c).unwrap_err();
        assert_eq!(block_on(host_call(c)).unwrap_err(), message);
    }
}

#[test]
fn simulated_pipe() {
    // A separate process avoids mutating the parallel test runner's environment.
    if env::var_os("DECKHAND_PIPE_FIXTURE").is_none() {
        let dir = tempfile::tempdir().unwrap();
        let result = std::process::Command::new(env::current_exe().unwrap())
            .args(["--exact", "tests::simulated_pipe"])
            .env("DECKHAND_PIPE_FIXTURE", "1")
            .env(
                "DECKHAND_TEST_INSTANCE",
                format!(".{}", Command::new("state.get").id),
            )
            .env("DECKHAND_TEST_DATA_DIR", dir.path())
            .env("DECKHAND_DATA_DIR", dir.path())
            .env_remove("DECKHAND_TRAY")
            .status()
            .unwrap();
        assert!(result.success());
        return;
    }
    assert!(!env::var("DECKHAND_TEST_INSTANCE").unwrap().is_empty());
    let server = std::thread::spawn(|| deckhand_host::run(true).unwrap());
    block_on(async {
        tokio::time::timeout(Duration::from_secs(8), async {
            while !host::ping().await {
                tokio::time::sleep(Duration::from_millis(20)).await;
            }
            let deck = Arc::new(Mutex::new(DeckStore::new(data_dir().unwrap())));
            let preferences = UiSettings {
                language: Some("zh-CN".into()),
                ..Default::default()
            };
            preferences.save(&data_dir().unwrap()).unwrap();
            let loaded = ui_settings_load().await;
            assert_eq!(loaded.settings, preferences);
            assert_eq!(loaded.effective_language, "zh-CN");
            let profile = load_profile(&deck).await.unwrap();
            assert!(
                profile.pages[0]
                    .widgets
                    .iter()
                    .any(|w| w.kind == "hdr" && w.target.as_deref() == Some("demo-display"))
            );
            let file = data_dir().unwrap().join("deck.json");
            let saved = fs::read(&file).unwrap();
            assert_eq!(
                serde_json::from_slice::<DeckProfile>(&saved).unwrap(),
                profile
            );
            let other = Arc::new(Mutex::new(DeckStore::new(data_dir().unwrap())));
            assert_eq!(load_profile(&other).await.unwrap(), profile);
            assert_eq!(load_profile(&deck).await.unwrap(), profile);
            assert_eq!(fs::read(&file).unwrap(), saved);
            let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel();
            let stream = tokio::spawn(host::subscribe(move |s| {
                let _ = tx.send(s);
            }));
            let first = rx.recv().await.unwrap();
            assert_eq!(first.devices.audio.devices[0].id, "demo-audio");
            let mut c = Command::new("audio.volume.set");
            c.value = Some(37.);
            assert!(host_call(c).await.unwrap().success);
            let changed = rx.recv().await.unwrap();
            assert!(changed.sequence > first.sequence);
            assert_eq!(changed.devices.audio.volume, 0.37);
            host::stop_fixture().await;
            server.join().unwrap();
            let restarted = std::thread::spawn(|| deckhand_host::run(true).unwrap());
            let fresh = rx.recv().await.unwrap();
            assert_ne!(fresh.epoch, first.epoch);
            stream.abort();
            host::stop_fixture().await;
            restarted.join().unwrap();
        })
        .await
        .unwrap();
    });
}

#[test]
fn first_run_preserves_corruption_and_lockout() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("deck.json");
    let deck = Arc::new(Mutex::new(DeckStore::new(dir.path())));
    fs::write(&file, "{").unwrap();
    block_on(load_profile(&deck)).unwrap();
    assert_eq!(fs::read_to_string(&file).unwrap(), "{");
    fs::remove_file(&file).unwrap();
    block_on(load_profile(&deck)).unwrap();
    assert!(!file.exists());
}

#[test]
fn first_run_loser_reloads_winner_after_discovery() {
    let dir = tempfile::tempdir().unwrap();
    let mut a = DeckStore::new(dir.path());
    let mut b = DeckStore::new(dir.path());
    let first = a.load();
    let second = b.load();
    assert_ne!(first.home_page_id, second.home_page_id);
    assert_eq!(a.initialize(first.clone()).unwrap(), first);
    assert_eq!(b.initialize(second).unwrap(), first);
    assert_eq!(a.load(), first);
}
