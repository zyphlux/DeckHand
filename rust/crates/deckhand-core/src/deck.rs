//! Deck construction, immutable edits and validated persistence.
use crate::{Error, Error::Invalid, Result, fits, model::*, named, settings, valid_id};
use std::{
    collections::HashSet,
    path::{Path, PathBuf},
};
use uuid::Uuid;

/// Widget identifiers accepted in a version 1 deck.
pub const KINDS: [&str; 24] = [
    "output-volume",
    "input-volume",
    "audio-device",
    "audio-cycle",
    "display-brightness",
    "display-sdr",
    "action",
    "scene",
    "bluetooth",
    "clock",
    "performance",
    "note",
    "output-picker",
    "input-picker",
    "app-volume",
    "mixer",
    "media",
    "hdr",
    "power-mode",
    "keep-awake",
    "lock",
    "screen-off",
    "launch",
    "preset",
];
/// Initial editor size in grid cells, as (width, height).
pub fn default_size(kind: &str, columns: i32) -> (i32, i32) {
    match kind {
        "output-volume" | "input-volume" | "display-brightness" | "display-sdr" | "app-volume"
        | "output-picker" | "input-picker" | "media" | "power-mode" => (columns.min(4), 1),
        "mixer" => (columns.min(4), 3),
        "clock" | "performance" | "note" => (2, 1),
        _ => (1, 1),
    }
}
/// Legacy pages inherit the deck width.
pub fn columns_of(profile: &DeckProfile, page: &DeckPage) -> i32 {
    page.columns
        .filter(|n| (2..=8).contains(n))
        .unwrap_or(profile.columns)
}
fn id() -> String {
    Uuid::new_v4().to_string()
}
fn page(name: &str, position: i32) -> DeckPage {
    DeckPage {
        id: id(),
        name: name.into(),
        position,
        widgets: vec![],
        columns: None,
    }
}
fn add(p: &mut DeckPage, kind: &str, target: Option<&str>) {
    let (width, height) = default_size(kind, 4);
    if let Ok(Some((x, y))) = find_space(p, 4, width, height) {
        p.widgets.push(DeckWidget {
            id: id(),
            kind: kind.into(),
            title: String::new(),
            x,
            y,
            width,
            height,
            target: target.map(String::from),
            text: None,
            accent: "auto".into(),
            icon: None,
            show_label: None,
            show_value: None,
            items: None,
            command: None,
            value: None,
        })
    }
}
pub fn create_default() -> DeckProfile {
    compact(None)
}
pub fn create_from_devices(state: &DeviceState) -> DeckProfile {
    compact(Some(state))
}
fn compact(state: Option<&DeviceState>) -> DeckProfile {
    let mut home = page("主页", 0);
    for kind in ["output-volume", "input-volume", "output-picker", "media"] {
        add(&mut home, kind, None)
    }
    if let Some(s) = state {
        // Reserve the final row for toggles after four fixed controls.
        for d in s
            .displays
            .iter()
            .filter(|d| d.brightness_supported)
            .take(24 - 4 - 1)
        {
            add(&mut home, "display-brightness", Some(&d.id))
        }
    }
    add(&mut home, "keep-awake", None);
    add(&mut home, "lock", None);
    if let Some(d) = state.and_then(|s| s.displays.iter().find(|d| d.hdr_supported)) {
        add(&mut home, "hdr", Some(&d.id))
    }
    if let Some(b) = state.and_then(|s| s.bluetooth.first()) {
        add(&mut home, "bluetooth", Some(&b.id))
    }
    let mut mixer = page("混音", 1);
    add(&mut mixer, "mixer", None);
    // The tray flyout gets its own short page instead of the whole home page.
    let mut tray = page("托盘", 2);
    for kind in ["output-volume", "output-picker", "input-volume", "media"] {
        add(&mut tray, kind, None)
    }
    DeckProfile {
        version: 1,
        home_page_id: home.id.clone(),
        columns: 4,
        flyout_page_id: Some(tray.id.clone()),
        pages: vec![home, mixer, tray],
    }
}

fn intersects(w: &DeckWidget, x: i32, y: i32, width: i32, height: i32) -> bool {
    x < w.x.saturating_add(w.width)
        && x + width > w.x
        && y < w.y.saturating_add(w.height)
        && y + height > w.y
}
/// First free rectangle in row-major order, or None when the grid is full.
pub fn find_space(
    page: &DeckPage,
    columns: i32,
    width: i32,
    height: i32,
) -> Result<Option<(i32, i32)>> {
    if !(2..=8).contains(&columns) || !(1..=columns).contains(&width) || !(1..=6).contains(&height)
    {
        return Err(Invalid("网格尺寸无效"));
    }
    for y in 0..=24 - height {
        for x in 0..=columns - width {
            if !page
                .widgets
                .iter()
                .any(|w| intersects(w, x, y, width, height))
            {
                return Ok(Some((x, y)));
            }
        }
    }
    Ok(None)
}
/// Check IDs, content, grid bounds, overlaps, ordering and the home reference.
pub fn validate(p: &DeckProfile) -> Result<()> {
    if p.version != 1 || !(2..=8).contains(&p.columns) || !(1..=15).contains(&p.pages.len()) {
        return Err(Invalid("主页配置版本或页面数量无效。"));
    }
    let mut ids = HashSet::new();
    let mut positions = HashSet::new();
    for page in &p.pages {
        if !valid_id(&page.id)
            || !ids.insert(&page.id)
            || !named(&page.name, 40)
            || !(-99..=99).contains(&page.position)
            || !positions.insert(page.position)
            || page.widgets.len() > 40
        {
            return Err(Invalid("页面名称、顺序或标识无效；位置编号不能重复。"));
        }
        if page.columns.is_some_and(|c| !(2..=8).contains(&c)) {
            return Err(Invalid("页面列数无效。"));
        }
        let cols = columns_of(p, page);
        for (i, w) in page.widgets.iter().enumerate() {
            if !valid_id(&w.id)
                || !ids.insert(&w.id)
                || !KINDS.contains(&w.kind.as_str())
                || !fits(&w.title, 60)
                || w.items
                    .as_ref()
                    .is_some_and(|items| items.len() > 12 || items.iter().any(|i| !named(i, 2048)))
                || (w.kind == "preset"
                    && (!w.command.as_deref().is_some_and(|t| {
                        t == "audio.app.volume.set" || crate::command::numeric(t)
                    }) || !w.value.is_some_and(|v| (0.0..=100.).contains(&v))))
                || (w.kind == "launch"
                    && !w
                        .target
                        .as_deref()
                        .is_some_and(crate::command::launch_target))
                || w.text.as_ref().is_some_and(|v| !fits(v, 500))
                || w.target.as_ref().is_some_and(|v| !fits(v, 2048))
                || !matches!(
                    w.accent.as_str(),
                    "auto" | "mint" | "blue" | "violet" | "amber"
                )
                || !(1..=cols).contains(&w.width)
                || !(1..=6).contains(&w.height)
                || !(0..=cols - w.width).contains(&w.x)
                || !(0..=24 - w.height).contains(&w.y)
            {
                return Err(Invalid("模块内容或尺寸无效。"));
            }
            if page.widgets[..i]
                .iter()
                .any(|other| intersects(other, w.x, w.y, w.width, w.height))
            {
                return Err(Invalid("模块位置重叠，请移动到空白位置。"));
            }
        }
    }
    if !p.pages.iter().any(|page| page.id == p.home_page_id) {
        return Err(Invalid("默认主页不存在。"));
    }
    if let Some(id) = &p.flyout_page_id
        && !p.pages.iter().any(|page| &page.id == id)
    {
        return Err(Invalid("托盘快捷面板页面不存在。"));
    }
    Ok(())
}
/// Append or replace a widget by ID and validate the resulting copy.
pub fn update_widget(p: &DeckProfile, page_id: &str, widget: DeckWidget) -> Result<DeckProfile> {
    let mut next = p.clone();
    let page = next
        .pages
        .iter_mut()
        .find(|a| a.id == page_id)
        .ok_or(Invalid("页面不存在"))?;
    page.widgets.retain(|w| w.id != widget.id);
    page.widgets.push(widget);
    validate(&next)?;
    Ok(next)
}
/// Remove a widget if present and validate the resulting copy.
pub fn remove_widget(p: &DeckProfile, page_id: &str, widget_id: &str) -> Result<DeckProfile> {
    let mut next = p.clone();
    for page in next.pages.iter_mut().filter(|a| a.id == page_id) {
        page.widgets.retain(|w| w.id != widget_id)
    }
    validate(&next)?;
    Ok(next)
}

/// A failed load returns a usable default and locks this store against overwrites.
pub struct DeckStore {
    path: PathBuf,
    load_error: Option<Error>,
    has_saved_file: bool,
}
impl DeckStore {
    pub fn new(dir: impl AsRef<Path>) -> Self {
        Self {
            path: dir.as_ref().join("deck.json"),
            load_error: None,
            has_saved_file: false,
        }
    }
    pub fn load_error(&self) -> Option<&Error> {
        self.load_error.as_ref()
    }
    pub fn has_saved_file(&self) -> bool {
        self.has_saved_file
    }
    pub fn load(&mut self) -> DeckProfile {
        let result = settings::load(&self.path).and_then(|p| {
            if let Some(ref p) = p {
                validate(p)?
            }
            Ok(p)
        });
        self.has_saved_file = !matches!(result, Ok(None));
        match result {
            Ok(Some(p)) => p,
            Ok(None) => create_default(),
            Err(e) => {
                self.load_error = Some(e);
                create_default()
            }
        }
    }
    /// Device discovery can race another window or process creating deck.json.
    pub fn initialize(&mut self, profile: DeckProfile) -> Result<DeckProfile> {
        if self.has_saved_file || self.load_error.is_some() {
            return Ok(self.load());
        }
        validate(&profile)?;
        match settings::publish(&self.path, serde_json::to_vec_pretty(&profile)?, false) {
            Ok(()) => {
                self.has_saved_file = true;
                Ok(profile)
            }
            Err(Error::Io(e)) if e.kind() == std::io::ErrorKind::AlreadyExists => Ok(self.load()),
            Err(e) => Err(e),
        }
    }
    pub fn save(&mut self, p: &DeckProfile) -> Result<()> {
        if self.load_error.is_some() {
            return Err(Invalid(
                "主页配置损坏，已保留原文件；请备份并移开 deck.json 后再保存。",
            ));
        }
        validate(p)?;
        // Preserve BOM, whitespace and omitted legacy defaults on an unchanged save.
        if settings::load::<DeckProfile>(&self.path)?.as_ref() == Some(p) {
            self.has_saved_file = true;
            return Ok(());
        }
        settings::save(&self.path, serde_json::to_vec_pretty(p)?)?;
        self.has_saved_file = true;
        Ok(())
    }
}
