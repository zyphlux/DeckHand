mod host;
mod launcher;
#[cfg(test)]
mod tests;
mod update;
mod windows;

use deckhand_core::{
    deck::DeckStore,
    model::{Command, DeckProfile, MetricsSnapshot, Reply},
    ui_settings::{UiSettings, effective_language},
};
use std::{
    env,
    path::PathBuf,
    sync::{Arc, Mutex},
};
use tauri::{Emitter, Manager, State};
use windows::{Destination, fit_flyout, open_window};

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
    let (profile, saved) = with_deck(deck, |store| {
        Ok((
            store.load(),
            store.has_saved_file() || store.load_error().is_some(),
        ))
    })
    .await?;
    if !saved
        && let Ok(Reply {
            success: true,
            state: Some(state),
            ..
        }) = host_call(Command::new("state.get")).await
    {
        let generated = deckhand_core::deck::create_from_devices(&state.devices);
        return with_deck(deck, move |store| {
            store.initialize(generated).map_err(|e| e.to_string())
        })
        .await;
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

#[derive(Clone, serde::Serialize)]
#[serde(rename_all = "PascalCase")]
struct UiSettingsView {
    #[serde(flatten)]
    settings: UiSettings,
    effective_language: &'static str,
}

impl From<UiSettings> for UiSettingsView {
    fn from(settings: UiSettings) -> Self {
        Self {
            effective_language: effective_language(&settings, &deckhand_win::user_ui_language()),
            settings,
        }
    }
}

#[tauri::command]
async fn ui_settings_load() -> UiSettingsView {
    tauri::async_runtime::spawn_blocking(|| {
        data_dir()
            .map(|dir| UiSettings::load(&dir))
            .unwrap_or_default()
            .into()
    })
    .await
    .unwrap_or_else(|_| UiSettings::default().into())
}

#[tauri::command]
async fn ui_settings_save(app: tauri::AppHandle, settings: UiSettings) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || {
        // Keep broadcasts in commit order when multiple windows save concurrently.
        static WRITER: Mutex<()> = Mutex::new(());
        let _guard = WRITER.lock().map_err(|_| "界面设置不可用")?;
        let dir = data_dir().map_err(|e| e.to_string())?;
        settings.save(&dir).map_err(|e| {
            eprintln!("Failed to save UI settings: {e}");
            "无法保存界面设置"
        })?;
        app.emit("deckhand://ui-settings", UiSettingsView::from(settings))
            .map_err(|_| "已保存界面设置，但未能通知其他窗口".to_owned())
    })
    .await
    .map_err(|_| "无法访问界面设置")?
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
                if let Err(e) = windows::open(&app, Destination::parse(&args)) {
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
            windows::open(
                app.handle(),
                Destination::parse(&env::args().collect::<Vec<_>>()),
            )?;
            Ok(())
        })
        .on_window_event(windows::on_event)
        .invoke_handler(tauri::generate_handler![
            host_call,
            metrics,
            deck_load,
            deck_save,
            ui_settings_load,
            ui_settings_save,
            open_window,
            fit_flyout,
            launcher::apps_list,
            launcher::app_icon,
            launcher::system_tools,
            launcher::pick_launch_target,
            update::update_status,
            update::update_check,
            update::update_set_enabled,
            update::update_set_beta,
            update::update_install,
            update::update_open
        ])
        .run(context)
        .expect("无法启动 DeckHand");
}
