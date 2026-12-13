//! `--budget <secs>`: run the app for a bounded time, print one JSON line, exit 0.
//! The UI bumps [`REDRAWS`] and stamps marks; after a warm-up the counters are reset and CPU
//! is measured over the window. Apps pass their own extra fields via [`start`].

use std::sync::OnceLock;
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::time::{Duration, Instant};

use crate::platform::{cpu_time, peak_rss_mb};

const WARMUP: Duration = Duration::from_secs(2);
const UNSET: u64 = u64::MAX;

static START: OnceLock<Instant> = OnceLock::new();
/// Real redraws in the window.
pub static REDRAWS: AtomicU64 = AtomicU64::new(0);
static FIRST_PAINT: Mark = Mark::new();

/// Time of the first event since [`start`], for cold-start numbers.
pub struct Mark(AtomicU64);

impl Mark {
    pub const fn new() -> Self {
        Self(AtomicU64::new(UNSET))
    }

    /// Records the elapsed time since `start` the first time it is called (no-op without `--budget`).
    pub fn set(&self) {
        if let Some(start) = START.get() {
            let us = start.elapsed().as_micros() as u64;
            let _ = self.0.compare_exchange(UNSET, us, Relaxed, Relaxed);
        }
    }

    /// Milliseconds, or `None` if it never happened.
    pub fn ms(&self) -> Option<f64> {
        Some(self.0.load(Relaxed))
            .filter(|&v| v != UNSET)
            .map(|v| v as f64 / 1e3)
    }
}

impl Default for Mark {
    fn default() -> Self {
        Self::new()
    }
}

/// First redraw that reached the content surface (window content on screen).
pub fn first_paint() {
    FIRST_PAINT.set();
}

/// An app-specific value in the report.
pub enum Val {
    /// Milliseconds with one decimal; `null` if it never happened.
    Ms(Option<f64>),
    Count(u64),
}

/// Measurements over the window; `extras` are the app's fields, printed between
/// `first_paint_ms` and `redraws`.
pub struct Report<'a> {
    pub cpu_pct: f64,
    pub peak_rss_mb: f64,
    pub first_paint_ms: Option<f64>,
    pub redraws: u64,
    pub extras: &'a [(&'a str, Val)],
}

impl Report<'_> {
    /// One JSON line; `null` for values that never happened (e.g. no frame without media).
    pub fn json(&self) -> String {
        let ms = |v: Option<f64>| v.map_or("null".to_owned(), |v| format!("{v:.1}"));
        let mut s = format!(
            r#"{{"cpu_pct":{:.2},"peak_rss_mb":{:.1},"first_paint_ms":{}"#,
            self.cpu_pct,
            self.peak_rss_mb,
            ms(self.first_paint_ms)
        );
        for (name, v) in self.extras {
            let v = match v {
                Val::Ms(v) => ms(*v),
                Val::Count(n) => n.to_string(),
            };
            s.push_str(&format!(r#","{name}":{v}"#));
        }
        s.push_str(&format!(r#","redraws":{}}}"#, self.redraws));
        s
    }
}

/// Starts the measuring thread; call first in `main` (the clock for cold start).
/// `reset` zeroes the app's own window counters after warm-up; `extras` reads its fields at the end.
pub fn start(secs: f64, reset: fn(), extras: fn() -> Vec<(&'static str, Val)>) {
    let _ = START.set(Instant::now());
    std::thread::spawn(move || {
        std::thread::sleep(WARMUP);
        REDRAWS.store(0, Relaxed);
        reset();
        let (cpu0, wall0) = (cpu_time().unwrap_or_default(), Instant::now());
        std::thread::sleep(Duration::from_secs_f64(secs));
        let cpu = cpu_time().unwrap_or_default().saturating_sub(cpu0);
        let report = Report {
            cpu_pct: 100.0 * cpu.as_secs_f64() / wall0.elapsed().as_secs_f64().max(1e-9),
            peak_rss_mb: peak_rss_mb().unwrap_or(0.0),
            first_paint_ms: FIRST_PAINT.ms(),
            redraws: REDRAWS.load(Relaxed),
            extras: &extras(),
        };
        println!("{}", report.json());
        std::process::exit(0);
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn json_shape() {
        let r = Report {
            cpu_pct: 1.234,
            peak_rss_mb: 92.0,
            first_paint_ms: Some(450.04),
            redraws: 3,
            extras: &[
                ("first_frame_ms", Val::Ms(None)),
                ("frames_received", Val::Count(10)),
            ],
        };
        assert_eq!(
            r.json(),
            r#"{"cpu_pct":1.23,"peak_rss_mb":92.0,"first_paint_ms":450.0,"first_frame_ms":null,"frames_received":10,"redraws":3}"#
        );
        let r = Report { extras: &[], ..r };
        assert_eq!(
            r.json(),
            r#"{"cpu_pct":1.23,"peak_rss_mb":92.0,"first_paint_ms":450.0,"redraws":3}"#
        );
    }

    #[test]
    fn mark_is_inert_before_start() {
        let m = Mark::new();
        m.set();
        assert_eq!(m.ms(), None);
    }
}
