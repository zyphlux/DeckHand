use deckhand_core::{deck, model::*, workflow};
use serde::{Serialize, de::DeserializeOwned};
use serde_json::{Value, json};

fn golden<T: DeserializeOwned + Serialize>(raw: &str) -> T {
    let model: T = serde_json::from_str(raw).unwrap();
    let encoded = serde_json::to_string(&model).unwrap();
    assert_eq!(
        serde_json::from_str::<Value>(&encoded).unwrap(),
        serde_json::from_str::<Value>(raw).unwrap()
    );
    model
}
#[test]
fn disk_records() {
    deck::validate(&golden(include_str!("fixtures/deck.json"))).unwrap();
    golden::<WindowSettings>(include_str!("fixtures/window.json"));
    let p = golden::<WorkflowProfile>(include_str!("fixtures/workflows.json"));
    workflow::validate_action(&p.actions[0]).unwrap();
    workflow::validate_scene(&p.scenes[0]).unwrap();
    assert_eq!(
        golden::<AudioSyncSettings>(include_str!("fixtures/audio-sync.json")),
        AudioSyncSettings::default()
    );
}
#[test]
fn reply_and_computed_color() {
    let reply: Reply = serde_json::from_str(include_str!("fixtures/reply.json")).unwrap();
    let devices = &reply.state.as_ref().unwrap().devices;
    assert!(
        devices.apps.is_empty()
            && devices.media.is_none()
            && devices.power.is_none()
            && !devices.keep_awake
    );
    let mut expected: Value = serde_json::from_str(include_str!("fixtures/reply.json")).unwrap();
    let d = &mut expected["State"]["Devices"];
    d["Apps"] = json!([]);
    d["Media"] = Value::Null;
    d["Power"] = Value::Null;
    d["KeepAwake"] = json!(false);
    for item in d["Displays"].as_array_mut().unwrap() {
        item["HdrSupported"] = json!(false)
    }
    assert_eq!(
        serde_json::from_slice::<Value>(&serde_json::to_vec(&reply).unwrap()).unwrap(),
        expected
    );
    let mut color = reply.state.unwrap().devices.displays.remove(0).color;
    color.sdr_white_nits = Some(90.);
    assert_eq!(serde_json::to_value(&color).unwrap()["SdrPercent"], 2.5);
    color.sdr_white_nits = None;
    assert_eq!(
        serde_json::to_value(color).unwrap()["SdrPercent"],
        Value::Null
    );
}
#[test]
fn omitted_defaults_and_case_sensitive_keys() {
    let c: Command =
        serde_json::from_value(json!({"Id":"abc","Type":"state.get","version":2})).unwrap();
    assert_eq!(
        serde_json::to_value(c).unwrap(),
        json!({"Id":"abc","Type":"state.get","ResourceId":null,"Value":null,"Version":1,"Action":null,"Scene":null})
    );
    assert_eq!(
        serde_json::from_str::<WindowSettings>("{}").unwrap(),
        WindowSettings::default()
    );
    let mut deck: Value = serde_json::from_str(include_str!("fixtures/deck.json")).unwrap();
    let page = deck["Pages"][0].as_object_mut().unwrap();
    page.remove("Columns");
    page["Widgets"][0].as_object_mut().unwrap().remove("Accent");
    let p: DeckProfile = serde_json::from_value(deck).unwrap();
    assert_eq!(p.pages[0].widgets[0].accent, "mint");
    assert_eq!(p.pages[0].columns, None);
}
#[test]
#[ignore = "reads local DeckHand settings only when explicitly requested"]
fn installed_deck_read_only() {
    let Some(root) = std::env::var_os("LOCALAPPDATA") else {
        return;
    };
    let dir = std::path::PathBuf::from(root).join("DeckHand");
    if !dir.join("deck.json").try_exists().unwrap() {
        return;
    }
    let mut store = deck::DeckStore::new(dir);
    let p = store.load();
    assert!(store.has_saved_file() && store.load_error().is_none());
    deck::validate(&p).unwrap();
}

#[test]
fn deck_bytes() {
    let raw = include_bytes!("fixtures/deck.json");
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("deck.json");
    std::fs::write(&path, raw).unwrap();
    let mut store = deck::DeckStore::new(dir.path());
    let p = store.load();
    // Compare the full encoder output with the fixture's checkout line endings.
    let lf = serde_json::to_string_pretty(&p).unwrap() + "\n";
    let encoded = if raw.ends_with(b"\r\n") {
        lf.replace('\n', "\r\n")
    } else {
        lf
    };
    assert_eq!(encoded.as_bytes(), raw);
    store.save(&p).unwrap();
    assert_eq!(std::fs::read(path).unwrap(), raw);
}
