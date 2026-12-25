use deckhand_core::{Error::Invalid, Result, model::MetricsSnapshot};
use std::time::Instant;
use windows::Win32::{
    Foundation::FILETIME,
    NetworkManagement::{IpHelper::*, Ndis::IfOperStatusUp},
    System::{
        SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX},
        Threading::GetSystemTimes,
    },
};

#[derive(Default)]
pub struct PerformanceSampler {
    previous: Option<(Counters, Instant)>,
}

#[derive(Clone, Copy)]
struct Counters {
    idle: u64,
    total: u64,
    rx: u64,
    tx: u64,
}

impl Counters {
    fn delta(self, old: Self, seconds: f64) -> (Option<f64>, Option<f64>, Option<f64>) {
        // Kernel time already includes idle time.
        let cpu = (self.total > old.total && self.idle >= old.idle).then(|| {
            (100.0 * (1.0 - (self.idle - old.idle) as f64 / (self.total - old.total) as f64))
                .clamp(0., 100.)
        });
        if seconds > 0. && seconds < 10. && self.rx >= old.rx && self.tx >= old.tx {
            (
                cpu,
                Some((self.rx - old.rx) as f64 / seconds),
                Some((self.tx - old.tx) as f64 / seconds),
            )
        } else {
            (cpu, None, None)
        }
    }
}

fn ticks(t: FILETIME) -> u64 {
    (u64::from(t.dwHighDateTime) << 32) | u64::from(t.dwLowDateTime)
}

fn read() -> Result<(Counters, MEMORYSTATUSEX)> {
    let (mut idle, mut kernel, mut user) = Default::default();
    let mut memory = MEMORYSTATUSEX {
        dwLength: size_of::<MEMORYSTATUSEX>() as u32,
        ..Default::default()
    };
    let mut table = std::ptr::null_mut();
    unsafe {
        GetSystemTimes(Some(&mut idle), Some(&mut kernel), Some(&mut user))
            .map_err(|_| Invalid("无法读取 CPU 时间"))?;
        GlobalMemoryStatusEx(&mut memory).map_err(|_| Invalid("无法读取内存"))?;
        GetIfTable2(&mut table)
            .ok()
            .map_err(|_| Invalid("无法读取网络流量"))?;
        // The flexible array has NumEntries rows and lives until FreeMibTable.
        let rows = std::slice::from_raw_parts(
            std::ptr::addr_of!((*table).Table).cast::<MIB_IF_ROW2>(),
            (*table).NumEntries as usize,
        );
        let mut counters = Counters {
            idle: ticks(idle),
            total: ticks(kernel) + ticks(user),
            rx: 0,
            tx: 0,
        };
        for row in rows {
            if row.OperStatus == IfOperStatusUp && row.Type != IF_TYPE_SOFTWARE_LOOPBACK {
                counters.rx = counters.rx.saturating_add(row.InOctets);
                counters.tx = counters.tx.saturating_add(row.OutOctets);
            }
        }
        FreeMibTable(table.cast());
        Ok((counters, memory))
    }
}

impl PerformanceSampler {
    pub fn sample(&mut self) -> MetricsSnapshot {
        let reading = read();
        let now = Instant::now();
        let t = time::OffsetDateTime::now_utc();
        let mut snapshot = MetricsSnapshot {
            observed_at: format!(
                "{}T{:02}:{:02}:{:02}.{:07}+00:00",
                t.date(),
                t.hour(),
                t.minute(),
                t.second(),
                t.nanosecond() / 100
            ),
            cpu_percent: None,
            memory_used: 0,
            memory_total: 0,
            receive_bytes_per_second: None,
            send_bytes_per_second: None,
            error: None,
        };
        match reading {
            Err(e) => snapshot.error = Some(e.to_string()),
            Ok((c, m)) => {
                snapshot.memory_used = m.ullTotalPhys - m.ullAvailPhys;
                snapshot.memory_total = m.ullTotalPhys;
                if let Some((old, then)) = self.previous.replace((c, now)) {
                    (
                        snapshot.cpu_percent,
                        snapshot.receive_bytes_per_second,
                        snapshot.send_bytes_per_second,
                    ) = c.delta(old, now.duration_since(then).as_secs_f64());
                }
            }
        }
        snapshot
    }
}

#[test]
fn deltas_handle_resets_and_stale_samples() {
    let old = Counters {
        idle: 10,
        total: 100,
        rx: 5,
        tx: 20,
    };
    let new = Counters {
        idle: 15,
        total: 120,
        rx: 15,
        tx: 60,
    };
    assert_eq!(new.delta(old, 0.5), (Some(75.), Some(20.), Some(80.)));
    assert_eq!(old.delta(new, 1.), (None, None, None));
    for seconds in [0., 10.] {
        assert_eq!(new.delta(old, seconds), (Some(75.), None, None));
    }
    assert_eq!(Counters { idle: 40, ..new }.delta(old, 1.).0, Some(0.));
}
