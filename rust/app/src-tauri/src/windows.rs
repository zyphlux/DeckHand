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
        .inner_size(FLYOUT_WIDTH, FLYOUT_DEFAULT_HEIGHT)
        .visible(false)
        .decorations(false)
        .resizable(false)
        .always_on_top(true)
        .skip_taskbar(true)
        .build()?;
    place_flyout(app, &window, FLYOUT_DEFAULT_HEIGHT)?;
    // The page calls fit_flyout once its controls have rendered, which shows the
    // window at its content height. Show it anyway if that never arrives.
    tauri::async_runtime::spawn(async move {
        tokio::time::sleep(std::time::Duration::from_millis(700)).await;
        if matches!(window.is_visible(), Ok(false)) {
            let _ = window.show();
            let _ = window.set_focus();
        }
    });
    Ok(())
}

const FLYOUT_WIDTH: f64 = 356.;
const FLYOUT_DEFAULT_HEIGHT: f64 = 480.;
const FLYOUT_MIN_HEIGHT: f64 = 160.;
const FLYOUT_MAX_HEIGHT: f64 = 640.;
/// Gap between the flyout and the work area's bottom-right corner.
const FLYOUT_MARGIN: f64 = 12.;

/// Clamps a requested flyout height (logical px) to what fits on screen.
fn flyout_height(requested: f64, work_area_height: f64) -> f64 {
    let max = FLYOUT_MAX_HEIGHT
        .min(work_area_height - 2. * FLYOUT_MARGIN)
        .max(FLYOUT_MIN_HEIGHT);
    if requested.is_finite() {
        requested.clamp(FLYOUT_MIN_HEIGHT, max)
    } else {
        FLYOUT_DEFAULT_HEIGHT.min(max)
    }
}

/// Sizes the flyout and anchors it to the bottom-right of the primary work area.
fn place_flyout<R: tauri::Runtime>(
    app: &AppHandle<R>,
    window: &tauri::WebviewWindow<R>,
    requested: f64,
) -> tauri::Result<()> {
    let Some(screen) = app.primary_monitor()? else {
        return window.set_size(tauri::LogicalSize::new(FLYOUT_WIDTH, requested));
    };
    let area = screen.work_area();
    let scale = screen.scale_factor();
    let height = flyout_height(requested, area.size.height as f64 / scale);
    window.set_size(tauri::LogicalSize::new(FLYOUT_WIDTH, height))?;
    let px = |logical: f64| (logical * scale).round() as i32;
    let x = area.position.x + (area.size.width as i32 - px(FLYOUT_WIDTH + FLYOUT_MARGIN)).max(0);
    let y = area.position.y + (area.size.height as i32 - px(height + FLYOUT_MARGIN)).max(0);
    window.set_position(tauri::PhysicalPosition::new(x, y))
}

/// Called by the flyout page with its content height; resizes and shows it.
#[tauri::command]
pub async fn fit_flyout(
    app: AppHandle,
    window: tauri::WebviewWindow,
    height: f64,
) -> Result<(), &'static str> {
    if window.label() != "flyout" {
        return Err("invalid_window_kind");
    }
    let shown = place_flyout(&app, &window, height).and_then(|()| {
        if !window.is_visible()? {
            window.show()?;
            window.set_focus()?;
        }
        Ok(())
    });
    shown.map_err(|e| {
        eprintln!("Failed to fit flyout: {e}");
        "window_open_failed"
    })
}

pub fn on_event(window: &tauri::Window, event: &WindowEvent) {
    if window.label() == "flyout" && matches!(event, WindowEvent::Focused(false)) {
        // WebView2 can briefly transfer focus during creation. Let the native
        // focus transition settle before dismissing a newly opened flyout.
        let window = window.clone();
        tauri::async_runtime::spawn(async move {
            tokio::time::sleep(std::time::Duration::from_millis(120)).await;
            // A flyout still hidden while it sizes itself has never had focus;
            // only dismiss one the user could have clicked away from.
            if matches!(window.is_visible(), Ok(true)) && matches!(window.is_focused(), Ok(false)) {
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
    fn flyout_height_fits_the_screen() {
        assert_eq!(flyout_height(300., 1040.), 300.);
        assert_eq!(flyout_height(40., 1040.), FLYOUT_MIN_HEIGHT);
        assert_eq!(flyout_height(2000., 1040.), FLYOUT_MAX_HEIGHT);
        // A short work area caps the flyout below the usual maximum.
        assert_eq!(flyout_height(600., 500.), 500. - 2. * FLYOUT_MARGIN);
        assert_eq!(flyout_height(600., 100.), FLYOUT_MIN_HEIGHT);
        assert_eq!(flyout_height(f64::NAN, 1040.), FLYOUT_DEFAULT_HEIGHT);
        assert_eq!(
            flyout_height(f64::INFINITY, 400.),
            400. - 2. * FLYOUT_MARGIN
        );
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
