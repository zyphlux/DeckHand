//! Deck construction, immutable edits and validated persistence.
use crate::{Error, Error::Invalid, Result, fits, model::*, named, settings, valid_id};
use std::{
    collections::HashSet,
    path::{Path, PathBuf},
};
use uuid::Uuid;

/// Widget identifiers accepted in a version 1 deck.
pub const KINDS: [&str; 12] = [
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
];
/// Initial editor size in grid cells, as (width, height).
pub fn default_size(kind: &str) -> (i32, i32) {
    match kind {
        "output-volume" | "input-volume" | "display-brightness" | "display-sdr" => (2, 2),
        _ => (2, 1),
    }
}
/// Legacy pages inherit the deck width.
pub fn columns_of(profile: &DeckProfile, page: &DeckPage) -> i32 {
    page.columns
        .filter(|n| (2..=6).contains(n))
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
fn profile(home: DeckPage) -> DeckProfile {
    DeckProfile {
        version: 1,
        home_page_id: home.id.clone(),
        columns: 4,
        pages: vec![page("快捷", -1), home, page("设备", 1)],
    }
}
fn add(
    home: &mut DeckPage,
    kind: &str,
    title: &str,
    height: i32,
    target: Option<&str>,
    text: Option<&str>,
) {
    if let Ok(Some((x, y))) = find_space(home, 4, 2, height) {
        home.widgets.push(DeckWidget {
            id: id(),
            kind: kind.into(),
            title: title.into(),
            x,
            y,
            width: 2,
            height,
            target: target.map(String::from),
            text: text.map(String::from),
            accent: "mint".into(),
        })
    }
}
fn home() -> DeckPage {
    let mut p = page("主页", 0);
    add(&mut p, "output-volume", "声音", 2, None, None);
    add(&mut p, "clock", "此刻", 1, None, None);
    p
}
/// Three pages with a basic home layout and fresh IDs.
pub fn create_default() -> DeckProfile {
    let mut p = home();
    add(
        &mut p,
        "note",
        "开始定制",
        1,
        None,
        Some("点击「编辑布局」添加模块，拖动标题调整位置。"),
    );
    profile(p)
}
/// Bind supported controls in discovery order, skipping tiles that do not fit.
pub fn create_from_devices(state: &DeviceState) -> DeckProfile {
    let mut p = home();
    add(&mut p, "performance", "负载", 1, None, None);
    for d in &state.displays {
        if d.brightness_supported {
            add(&mut p, "display-brightness", &d.name, 2, Some(&d.id), None)
        }
        if d.color.mode == "HDR" {
            add(
                &mut p,
                "display-sdr",
                &format!("{} SDR", d.name),
                1,
                Some(&d.id),
                None,
            )
        }
    }
    for b in &state.bluetooth {
        add(&mut p, "bluetooth", &b.name, 1, Some(&b.id), None)
    }
    profile(p)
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
    if !(2..=6).contains(&columns) || !(1..=columns).contains(&width) || !(1..=6).contains(&height)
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
    if p.version != 1 || !(2..=6).contains(&p.columns) || !(1..=15).contains(&p.pages.len()) {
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
        if page.columns.is_some_and(|c| !(2..=6).contains(&c)) {
            return Err(Invalid("页面列数无效。"));
        }
        let cols = columns_of(p, page);
        for (i, w) in page.widgets.iter().enumerate() {
            if !valid_id(&w.id)
                || !ids.insert(&w.id)
                || !KINDS.contains(&w.kind.as_str())
                || !named(&w.title, 60)
                || w.text.as_ref().is_some_and(|v| !fits(v, 500))
                || w.target.as_ref().is_some_and(|v| !fits(v, 2048))
                || !matches!(w.accent.as_str(), "mint" | "blue" | "violet" | "amber")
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
    pub fn save(&mut self, p: &DeckProfile) -> Result<()> {
        if self.load_error.is_some() {
            return Err(Invalid(
                "主页配置损坏，已保留原文件；请备份并移开 deck.json 后再保存。",
            ));
        }
        validate(p)?;
        settings::save(&self.path, serde_json::to_vec_pretty(p)?)?;
        self.has_saved_file = true;
        Ok(())
    }
}
