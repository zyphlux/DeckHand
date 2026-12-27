use tauri::{
    AppHandle, Emitter, EventTarget, Manager, WebviewUrl, WebviewWindowBuilder, WindowEvent,
};

#[derive(Debug, PartialEq)]
pub enum Destination<'a> {
    Main(Option<&'a str>),
    Flyout,
}

impl<'a> Destination<'a> {
    pub fn parse(args: &[String]) -> Self {
        match args
            .windows(2)
            .find(|pair| pair[0] == "--window")
            .map(|pair| pair[1].as_str())
        {
            Some("studio") => Self::Main(Some("devices")),
            Some("main") => Self::Main(Some("control")),
            Some("flyout") => Self::Flyout,
            Some("automate") => Self::Main(Some("automate")),
            Some("settings") => Self::Main(Some("settings")),
            // The tray's update balloon and menu item.
            Some("update") => Self::Main(Some("settings/update")),
            _ => Self::Main(None),
        }
    }

    fn from_ipc(kind: &str, view: Option<&'a str>) -> Result<Self, &'static str> {
        if let Some(view) = view {
            let mut parts = view.split('/');
            if !matches!(
                parts.next(),
                Some("control" | "devices" | "automate" | "settings")
            ) || parts.next().is_some_and(|section| {
                !(1..=16).contains(&section.len())
                    || !section.bytes().all(|b| b.is_ascii_lowercase())
            }) || parts.next().is_some()
            {
                return Err("invalid_view");
            }
        }
        match kind {
            "main" => Ok(Self::Main(view)),
            "flyout" => Ok(Self::Flyout),
            _ => Err("invalid_window_kind"),
        }
    }

    fn route(&self) -> String {
        match self {
            Self::Main(Some(view)) => format!("/?view={view}"),
            Self::Main(None) => "/".into(),
            Self::Flyout => "/flyout".into(),
        }
    }
}

#[derive(Clone, serde::Serialize)]
#[serde(rename_all = "PascalCase")]
struct Navigate<'a> {
    view: &'a str,
}

#[tauri::command]
pub async fn open_window(
    app: AppHandle,
    kind: String,
    view: Option<String>,
) -> Result<(), &'static str> {
    let destination = Destination::from_ipc(&kind, view.as_deref())?;
    open(&app, destination).map_err(|e| {
        eprintln!("Failed to open window: {e}");
        "window_open_failed"
    })
}

pub fn open(app: &AppHandle, destination: Destination<'_>) -> tauri::Result<()> {
    let label = match destination {
        Destination::Main(_) => "main",
        Destination::Flyout => "flyout",
    };
    if let Some(window) = app.get_webview_window(label) {
        window.unminimize()?;
        window.set_focus()?;
        if let Destination::Main(Some(view)) = destination {
            window.emit_to(
                EventTarget::webview_window(label),
                "deckhand://navigate",
                Navigate { view },
            )?;
        }
        return Ok(());
    }
    let builder =
        WebviewWindowBuilder::new(app, label, WebviewUrl::App(destination.route().into()))
            .title("DeckHand");
    if destination != Destination::Flyout {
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn launch_routes() {
        for (arg, route) in [
            ("main", "/?view=control"),
            ("studio", "/?view=devices"),
            ("flyout", "/flyout"),
            ("automate", "/?view=automate"),
            ("settings", "/?view=settings"),
            ("update", "/?view=settings/update"),
            ("https://example.org", "/"),
        ] {
            assert_eq!(
                Destination::parse(&["app".into(), "--window".into(), arg.into()]).route(),
                route
            );
        }
        assert_eq!(Destination::parse(&[]).route(), "/");
    }

    #[test]
    fn ipc_routes_and_payload() {
        assert_eq!(Destination::from_ipc("main", None).unwrap().route(), "/");
        assert_eq!(
            Destination::from_ipc("flyout", None).unwrap().route(),
            "/flyout"
        );
        for view in [
            "control",
            "devices/audio",
            "automate/a",
            "settings/abcdefghijklmnop",
        ] {
            let dest = Destination::from_ipc("main", Some(view)).unwrap();
            assert_eq!(dest.route(), format!("/?view={view}"));
            assert_eq!(
                serde_json::to_value(Navigate { view }).unwrap(),
                serde_json::json!({"View": view})
            );
        }
    }

    #[test]
    fn rejects_invalid_ipc_destinations() {
        for kind in ["studio", "", "Main", "/flyout"] {
            assert!(Destination::from_ipc(kind, None).is_err());
        }
        for view in [
            "",
            "studio",
            "Devices",
            "devices/",
            "devices/audio/",
            "devices/a/b",
            "control/abcdefghijklmnopq",
            "automate/A",
            "devices/é",
            "settings/a1",
            "control/..",
            "control?x",
            "devices/audio#x",
            "devices/%2f",
        ] {
            for kind in ["main", "flyout"] {
                assert!(Destination::from_ipc(kind, Some(view)).is_err(), "{view}");
            }
        }
    }
}
