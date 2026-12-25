mod host;
#[cfg(test)]
mod tests;
mod windows;

use deckhand_core::{
    deck::DeckStore,
    model::{Command, DeckProfile, MetricsSnapshot, Reply},
};
use std::{
    env,
    path::PathBuf,
    sync::{Arc, Mutex},
};
use tauri::{Emitter, Manager, State};
use windows::{Kind, open_window};

#[tauri::command]
async fn host_call(command: Command) -> Result<Reply, String> {
    host::call(command).await
}

#[tauri::command]
async fn metrics() -> Result<MetricsSnapshot, String> {
    let reply = host_call(Command::new("metrics.get")).await?;
    reply.metrics.ok_or(reply.message)
}

type Deck = Arc<Mutex<DeckStore>>;

fn data_dir() -> std::io::Result<PathBuf> {
    if let Some(dir) = env::var_os("DECKHAND_DATA_DIR") {
        return Ok(dir.into());
    }
    env::var_os("LOCALAPPDATA")
        .map(|dir| PathBuf::from(dir).join("DeckHand"))
        .ok_or_else(|| std::io::Error::other("找不到本地应用数据目录"))
}

async fn with_deck<T: Send + 'static>(
    deck: &Deck,
    f: impl FnOnce(&mut DeckStore) -> Result<T, String> + Send + 'static,
) -> Result<T, String> {
    let deck = deck.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let mut store = deck.lock().map_err(|_| "布局配置不可用")?;
        f(&mut store)
    })
    .await
    .map_err(|_| "无法访问布局配置")?
}

#[tauri::command]
async fn deck_load(deck: State<'_, Deck>) -> Result<DeckProfile, String> {
    load_profile(&deck).await
}

async fn load_profile(deck: &Deck) -> Result<DeckProfile, String> {
    let (profile, saved) =
        with_deck(deck, |store| Ok((store.load(), store.has_saved_file()))).await?;
    if !saved
        && let Ok(Reply {
            success: true,
            state: Some(state),
            ..
        }) = host_call(Command::new("state.get")).await
    {
        return Ok(deckhand_core::deck::create_from_devices(&state.devices));
    }
    Ok(profile)
}

#[tauri::command]
async fn deck_save(deck: State<'_, Deck>, profile: DeckProfile) -> Result<(), String> {
    save(&deck, profile).await
}

async fn save(deck: &Deck, profile: DeckProfile) -> Result<(), String> {
    with_deck(deck, move |store| {
        // A webview may invoke save before load, or after an external edit.
        store.load();
        store.save(&profile).map_err(|e| e.to_string())
    })
    .await
}

pub fn run() {
    let mut context = tauri::generate_context!();
    if let Ok(suffix) = env::var("DECKHAND_TEST_INSTANCE")
        && !suffix.is_empty()
    {
        use std::hash::{DefaultHasher, Hash, Hasher};
        let mut hash = DefaultHasher::new();
        suffix.hash(&mut hash);
        context
            .config_mut()
            .identifier
            .push_str(&format!(".test{:x}", hash.finish()));
    }
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, args, _| {
            let app = app.clone();
            tauri::async_runtime::spawn(async move {
                if let Err(e) = windows::open(&app, Kind::parse(&args)) {
                    eprintln!("{e}");
                }
            });
        }))
        .setup(|app| {
            app.manage(Arc::new(Mutex::new(DeckStore::new(data_dir()?))));
            if let Err(e) = tauri::async_runtime::block_on(host::ensure()) {
                eprintln!("主机启动失败：{e}");
            }
            let handle = app.handle().clone();
            tauri::async_runtime::spawn(host::subscribe(move |state| {
                let _ = handle.emit("deckhand://state", state);
            }));
            windows::open(app.handle(), Kind::parse(&env::args().collect::<Vec<_>>()))?;
            Ok(())
        })
        .on_window_event(windows::on_event)
        .invoke_handler(tauri::generate_handler![
            host_call,
            metrics,
            deck_load,
            deck_save,
            open_window
        ])
        .run(context)
        .expect("无法启动 DeckHand");
}
