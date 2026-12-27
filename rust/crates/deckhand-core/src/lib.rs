//! DeckHand domain: models, validation, command service. No Windows APIs here.
pub mod command;
pub mod deck;
pub mod frame;
pub mod model;
pub mod settings;
pub mod sim;
pub mod ui_settings;
pub mod update;
pub mod workflow;

/// Errors from adapters, persistence, validation and framing.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("{0}")]
    Invalid(&'static str),
    #[error("{0}")]
    Device(String),
    #[error(transparent)]
    Io(#[from] std::io::Error),
    #[error(transparent)]
    Json(#[from] serde_json::Error),
    #[error(
        "场景已完成 {completed}/{total} 步；第 {step} 步失败：{source}。已停止后续动作，未回滚。"
    )]
    Scene {
        completed: usize,
        total: usize,
        step: usize,
        source: Box<Error>,
    },
}
pub type Result<T> = std::result::Result<T, Error>;

fn valid_id(id: &str) -> bool {
    let id = id.trim();
    if let Some(inner) = id.strip_prefix('(').and_then(|v| v.strip_suffix(')')) {
        return inner.len() == 36 && uuid::Uuid::try_parse(inner).is_ok();
    }
    // Guid.TryParse also accepts the hexadecimal initializer ("X") format.
    if id.starts_with('{') && id.contains(',') {
        let compact: String = id.chars().filter(|c| !c.is_whitespace()).collect();
        let Some((head, tail)) = compact
            .strip_prefix('{')
            .and_then(|v| v.strip_suffix("}}"))
            .and_then(|v| v.split_once(",{"))
        else {
            return false;
        };
        let hex = |s: &str| {
            s.strip_prefix("0x")
                .or_else(|| s.strip_prefix("0X"))
                .and_then(|digits| u32::from_str_radix(digits, 16).ok())
        };
        return head.split(',').count() == 3
            && head.split(',').all(|s| hex(s).is_some())
            && tail.split(',').count() == 8
            && tail.split(',').all(|s| hex(s).is_some_and(|v| v <= 255));
    }
    matches!(id.len(), 32 | 36 | 38) && uuid::Uuid::try_parse(id).is_ok()
}
fn fits(text: &str, max: usize) -> bool {
    text.encode_utf16().count() <= max
}
fn named(text: &str, max: usize) -> bool {
    !text.trim().is_empty() && fits(text, max)
}
