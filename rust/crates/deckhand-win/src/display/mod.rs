//! Each request owns a dedicated thread. Unlike killing the C# worker process,
//! detaching cannot interrupt a driver. A hung call may retain handles and a
//! thread until it returns or the host exits. A write in flight may still land.
//! Never hold a shared lock across a driver call or retry a timed-out write.
mod color;
mod hardware;

use deckhand_core::model::DisplayItem;
use std::{
    sync::mpsc,
    thread,
    time::{Duration, Instant},
};

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("显示器调用超时，结果未确认；写入可能已发生，请刷新确认")]
    Timeout,
    #[error("显示器工作线程启动失败或意外退出")]
    Worker,
    #[error("亮度百分比或范围无效")]
    Range,
    #[error("{0}：{1}")]
    Windows(&'static str, i32),
    #[error("{0}")]
    Device(&'static str),
}
type Result<T> = std::result::Result<T, Error>;
const TIMEOUT: Duration = Duration::from_secs(10);

fn check(deadline: Instant) -> Result<()> {
    if Instant::now() >= deadline {
        Err(Error::Timeout)
    } else {
        Ok(())
    }
}

fn bounded<T: Send + 'static>(
    limit: Duration,
    call: impl FnOnce(Instant) -> Result<T> + Send + 'static,
) -> Result<T> {
    let deadline = Instant::now() + limit;
    let (tx, rx) = mpsc::channel();
    thread::Builder::new()
        .name("deckhand-display".into())
        .spawn(move || {
            let _ = tx.send(call(deadline));
        })
        .map_err(|_| Error::Worker)?;
    rx.recv_timeout(deadline.saturating_duration_since(Instant::now()))
        .map_err(|e| match e {
            mpsc::RecvTimeoutError::Timeout => Error::Timeout,
            mpsc::RecvTimeoutError::Disconnected => Error::Worker,
        })?
}

fn wide(s: &[u16]) -> String {
    String::from_utf16_lossy(s.split(|&c| c == 0).next().unwrap_or_default())
}

pub fn set_hdr(id: &str, enabled: bool) -> Result<()> {
    let id = id.to_owned();
    bounded(TIMEOUT, move |deadline| color::hdr(&id, enabled, deadline))
}
pub fn read() -> Result<Vec<DisplayItem>> {
    bounded(TIMEOUT, |deadline| hardware::scan(None, deadline))
}

pub fn percent_to_raw(percent: f64, min: u32, max: u32) -> Result<u32> {
    if !(0.0..=100.0).contains(&percent) || max <= min {
        return Err(Error::Range);
    }
    Ok(min + ((max - min) as f64 * percent / 100.).round() as u32)
}

fn raw_percent(raw: u32, min: u32, max: u32) -> f64 {
    100. * (raw - min) as f64 / (max - min) as f64
}

pub fn set_hardware_percent(id: &str, percent: f64) -> Result<f64> {
    let id = id.to_owned();
    bounded(TIMEOUT, move |deadline| {
        let items = hardware::scan(Some((&id, percent)), deadline)?;
        let item = items
            .iter()
            .find(|i| i.id == id)
            .ok_or(Error::Device("显示器已离线"))?;
        if !item.brightness_supported {
            return Err(Error::Device("映射不明确、不支持或亮度超出范围"));
        }
        Ok(raw_percent(item.current, item.minimum, item.maximum))
    })
}

pub fn percent_to_nits(percent: f64) -> Result<f64> {
    Ok(80. + 4. * percent_to_raw(percent, 0, 100)? as f64)
}
pub fn nits_to_percent(nits: f64) -> f64 {
    (nits - 80.) / 4.
}

pub fn set_sdr_brightness(id: &str, percent: f64) -> Result<f64> {
    let id = id.to_owned();
    let nits = percent_to_nits(percent)?;
    bounded(TIMEOUT, move |deadline| color::set(&id, nits, deadline))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn hardware_quantisation() {
        for (p, raw, actual) in [
            (0., 10, 0.),
            (12.5, 11, 25.),
            (61., 12, 50.),
            (100., 14, 100.),
        ] {
            assert_eq!(percent_to_raw(p, 10, 14).expect("valid"), raw);
            assert_eq!(raw_percent(raw, 10, 14), actual);
        }
        for p in [-1., 101., f64::NAN, f64::INFINITY] {
            assert!(percent_to_raw(p, 0, 100).is_err());
        }
        assert!(percent_to_raw(50., 10, 10).is_err());
    }
    #[test]
    fn sdr_levels() {
        for (p, nits) in [(0., 80.), (50.5, 284.), (100., 480.)] {
            assert_eq!(percent_to_nits(p).expect("valid"), nits);
            assert_eq!(nits_to_percent(nits), p.round());
        }
        assert!(percent_to_nits(f64::NAN).is_err());
    }
    #[test]
    fn timeout_detaches_slow_call() {
        let (release, wait) = mpsc::channel();
        let result = bounded(Duration::from_millis(20), move |_| {
            let _ = wait.recv_timeout(Duration::from_secs(2));
            Ok(())
        });
        assert!(matches!(result, Err(Error::Timeout)));
        release.send(()).expect("worker still waiting");
        assert_eq!(
            bounded(Duration::from_secs(1), |_| Ok(42)).expect("fresh worker"),
            42
        );
    }
}
