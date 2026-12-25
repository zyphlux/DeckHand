use tauri::{AppHandle, Manager, WebviewUrl, WebviewWindowBuilder, WindowEvent};

#[derive(Clone, Copy, Debug, PartialEq, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    Main,
    Studio,
    Flyout,
}

impl Kind {
    pub fn parse(args: &[String]) -> Self {
        match args
            .windows(2)
            .find(|pair| pair[0] == "--window")
            .map(|pair| pair[1].as_str())
        {
            Some("studio") => Self::Studio,
            Some("flyout") => Self::Flyout,
            _ => Self::Main,
        }
    }
}

#[tauri::command]
pub async fn open_window(app: AppHandle, kind: Kind) -> Result<(), String> {
    open(&app, kind).map_err(|e| format!("无法打开窗口：{e}"))
}

pub fn open(app: &AppHandle, kind: Kind) -> tauri::Result<()> {
    let (label, route, title) = match kind {
        Kind::Main => ("main", "/", "DeckHand"),
        Kind::Studio => ("studio", "/studio", "DeckHand · 工作室"),
        Kind::Flyout => ("flyout", "/flyout", "DeckHand · 快速控制"),
    };
    if let Some(window) = app.get_webview_window(label) {
        window.unminimize()?;
        return window.set_focus();
    }
    let builder = WebviewWindowBuilder::new(app, label, WebviewUrl::App(route.into())).title(title);
    if kind != Kind::Flyout {
        builder
            .inner_size(1100., 760.)
            .min_inner_size(360., 320.)
            .build()?;
        return Ok(());
    }
    let window = builder
        .inner_size(356., 480.)
        .visible(false)
        .decorations(false)
        .resizable(false)
        .always_on_top(true)
        .skip_taskbar(true)
        .build()?;
    if let Some(screen) = app.primary_monitor()? {
        let area = screen.work_area();
        let scale = screen.scale_factor();
        let x = area.position.x + (area.size.width as i32 - (368. * scale).round() as i32).max(0);
        let y = area.position.y + (area.size.height as i32 - (492. * scale).round() as i32).max(0);
        window.set_position(tauri::PhysicalPosition::new(x, y))?;
    }
    window.show()?;
    window.set_focus()
}

pub fn on_event(window: &tauri::Window, event: &WindowEvent) {
    if window.label() == "flyout" && matches!(event, WindowEvent::Focused(false)) {
        // WebView2 can briefly transfer focus during creation. Let the native
        // focus transition settle before dismissing a newly opened flyout.
        let window = window.clone();
        tauri::async_runtime::spawn(async move {
            tokio::time::sleep(std::time::Duration::from_millis(120)).await;
            if matches!(window.is_focused(), Ok(false)) {
                let _ = window.close();
            }
        });
    }
    // Tauri destroys closed windows and exits on destruction of the last one.
}

#[test]
fn routes() {
    for (arg, expected) in [
        ("main", Kind::Main),
        ("studio", Kind::Studio),
        ("flyout", Kind::Flyout),
        ("https://example.org", Kind::Main),
    ] {
        assert_eq!(
            Kind::parse(&["app".into(), "--window".into(), arg.into()]),
            expected
        );
    }
    assert_eq!(Kind::parse(&[]), Kind::Main);
}
