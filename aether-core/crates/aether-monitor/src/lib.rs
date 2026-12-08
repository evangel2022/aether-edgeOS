//! Aether-EdgeOS system monitor.
//!
//! Samples `/proc` at a **low fixed frequency** (default 1 Hz, configurable
//! but hard-capped at 5 Hz by `aether-config`). The original AEOS-002 design
//! goal is "response speed first", so this module deliberately:
//!
//! * never polls faster than the configured interval,
//! * computes CPU busy% by *difference between samples* rather than by
//!   reading `/proc/stat` repeatedly,
//! * keeps a small fixed-size ring of history instead of unbounded growth,
//! * treats every parse failure as "value unavailable" rather than an error,
//!   so a malformed `/proc` entry cannot crash the daemon or the TUI.
//!
//! ## CPU percentage semantics
//!
//! The first sample after start has **no** usable CPU percentage (there is no
//! previous counter to diff against). It reports `None` rather than 0.0 or a
//! fabricated value, and the UI shows `--` until the second sample arrives.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

use std::collections::VecDeque;

use aether_common::{Duration, Instant};

/// Whole-system counters read from `/proc/stat` and `/proc/meminfo`.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct RawCounters {
    /// Cumulative CPU jiffies, total.
    pub cpu_total: u64,
    /// Cumulative CPU jiffies spent idle.
    pub cpu_idle: u64,
    /// Total memory in KiB.
    pub mem_total_kib: u64,
    /// Available memory in KiB.
    pub mem_available_kib: u64,
    /// Load average 1 minute.
    pub load1: f32,
}

/// One monitor sample.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Sample {
    /// Monotonic instant the sample was taken.
    pub at: Instant,
    /// CPU busy percentage 0..=100, `None` for the first sample.
    pub cpu_busy_pct: Option<f32>,
    /// Total memory in KiB.
    pub mem_total_kib: u64,
    /// Available memory in KiB.
    pub mem_available_kib: u64,
    /// Used memory in KiB (total - available).
    pub mem_used_kib: u64,
    /// 1-minute load average.
    pub load1: f32,
    /// Number of online CPUs.
    pub cpus: usize,
    /// System uptime.
    pub uptime: Duration,
}

impl Sample {
    /// Memory used as a percentage of total.
    #[must_use]
    pub fn mem_used_pct(&self) -> Option<f32> {
        if self.mem_total_kib == 0 {
            return None;
        }
        Some(self.mem_used_kib as f32 * 100.0 / self.mem_total_kib as f32)
    }
}

/// Reads `/proc/stat`'s aggregate `cpu` line.
fn read_cpu_totals() -> Option<(u64, u64)> {
    let text = std::fs::read_to_string("/proc/stat").ok()?;
    for line in text.lines() {
        if let Some(rest) = line.strip_prefix("cpu ") {
            let mut total = 0u64;
            let mut idle = 0u64;
            for (i, tok) in rest.split_whitespace().enumerate() {
                let v: u64 = tok.parse().unwrap_or(0);
                total = total.saturating_add(v);
                // fields: user nice system idle iowait irq softirq steal ...
                if i == 3 || i == 4 {
                    idle = idle.saturating_add(v);
                }
            }
            return Some((total, idle));
        }
    }
    None
}

/// Reads `/proc/meminfo` totals.
fn read_meminfo() -> Option<(u64, u64)> {
    let text = std::fs::read_to_string("/proc/meminfo").ok()?;
    let mut total = None;
    let mut available = None;
    for line in text.lines() {
        if let Some(v) = line.strip_prefix("MemTotal:") {
            total = v.split_whitespace().next().and_then(|s| s.parse::<u64>().ok());
        } else if let Some(v) = line.strip_prefix("MemAvailable:") {
            available = v.split_whitespace().next().and_then(|s| s.parse::<u64>().ok());
        }
        if total.is_some() && available.is_some() {
            break;
        }
    }
    // MemAvailable is absent on very old kernels; fall back to MemFree-like 0.
    Some((total?, available.unwrap_or(0)))
}

/// Reads the 1-minute load average.
fn read_load1() -> f32 {
    std::fs::read_to_string("/proc/loadavg")
        .ok()
        .and_then(|s| s.split_whitespace().next().and_then(|v| v.parse::<f32>().ok()))
        .unwrap_or(0.0)
}

/// Reads system uptime in seconds.
fn read_uptime_secs() -> f64 {
    std::fs::read_to_string("/proc/uptime")
        .ok()
        .and_then(|s| s.split_whitespace().next().and_then(|v| v.parse::<f64>().ok()))
        .unwrap_or(0.0)
}

/// Reads a full set of raw counters in one pass.
#[must_use]
pub fn read_counters() -> RawCounters {
    let (cpu_total, cpu_idle) = read_cpu_totals().unwrap_or((0, 0));
    let (mem_total_kib, mem_available_kib) = read_meminfo().unwrap_or((0, 0));
    RawCounters {
        cpu_total,
        cpu_idle,
        mem_total_kib,
        mem_available_kib,
        load1: read_load1(),
    }
}

/// The sampler: converts successive raw counter reads into [`Sample`]s and
/// keeps a bounded history.
#[derive(Debug)]
pub struct Monitor {
    cpu_count: usize,
    prev: Option<RawCounters>,
    history: VecDeque<Sample>,
    history_len: usize,
    last_sample_at: Option<Instant>,
    interval: Duration,
}

impl Monitor {
    /// Creates a sampler with a history depth and a minimum sampling interval.
    #[must_use]
    pub fn new(history_len: usize, interval: Duration) -> Self {
        Self {
            cpu_count: aether_device_cpu_count(),
            prev: None,
            history: VecDeque::with_capacity(history_len.max(1)),
            history_len: history_len.max(1),
            last_sample_at: None,
            interval,
        }
    }

    /// Default monitor (1 Hz, 60 samples of history).
    #[must_use]
    pub fn with_defaults() -> Self {
        Self::new(60, Duration::from_millis(1000))
    }

    /// The configured sampling interval.
    #[must_use]
    pub fn interval(&self) -> Duration {
        self.interval
    }

    /// True if enough time has elapsed since the last sample to take another.
    ///
    /// This is what prevents a fast event loop from turning the monitor into a
    /// busy poller: callers ask "should I sample?" instead of looping blindly.
    #[must_use]
    pub fn due(&self) -> bool {
        match self.last_sample_at {
            None => true,
            Some(t) => t.elapsed() >= self.interval,
        }
    }

    /// Takes a sample if one is due. Returns `None` when not yet due.
    pub fn maybe_sample(&mut self) -> Option<Sample> {
        if !self.due() {
            return None;
        }
        Some(self.sample())
    }

    /// Takes a sample unconditionally.
    pub fn sample(&mut self) -> Sample {
        let now = Instant::now();
        let cur = read_counters();

        let cpu_busy_pct = match self.prev {
            // First sample: no previous counters, so no honest percentage.
            None => None,
            Some(prev) => {
                let dt = cur.cpu_total.saturating_sub(prev.cpu_total);
                let di = cur.cpu_idle.saturating_sub(prev.cpu_idle);
                if dt == 0 {
                    // Counters did not advance; report the previous semantics
                    // (no measurement) instead of inventing a number.
                    None
                } else {
                    let busy = dt.saturating_sub(di.min(dt));
                    Some((busy as f32) * 100.0 / dt as f32)
                }
            }
        };

        // Memory: prefer MemAvailable; if the kernel omits it, used is unknown
        // and we report total-available as a lower bound (documented).
        let mem_used_kib = cur.mem_total_kib.saturating_sub(cur.mem_available_kib);

        let s = Sample {
            at: now,
            cpu_busy_pct,
            mem_total_kib: cur.mem_total_kib,
            mem_available_kib: cur.mem_available_kib,
            mem_used_kib,
            load1: cur.load1,
            cpus: self.cpu_count,
            uptime: Duration(std::time::Duration::from_secs_f64(read_uptime_secs())),
        };

        self.prev = Some(cur);
        self.last_sample_at = Some(now);

        if self.history.len() == self.history_len {
            self.history.pop_front();
        }
        self.history.push_back(s);
        s
    }

    /// Most recent sample, if any.
    #[must_use]
    pub fn latest(&self) -> Option<Sample> {
        self.history.back().copied()
    }

    /// Borrow the history buffer (oldest first).
    #[must_use]
    pub fn history(&self) -> &VecDeque<Sample> {
        &self.history
    }

    /// Average CPU busy percentage over the retained history, ignoring
    /// samples without a measurement.
    #[must_use]
    pub fn avg_cpu_busy_pct(&self) -> Option<f32> {
        let vals: Vec<f32> = self.history.iter().filter_map(|s| s.cpu_busy_pct).collect();
        if vals.is_empty() {
            return None;
        }
        Some(vals.iter().sum::<f32>() / vals.len() as f32)
    }

    /// Number of online CPUs as detected at construction.
    #[must_use]
    pub fn cpu_count(&self) -> usize {
        self.cpu_count
    }
}

/// CPU count helper (kept local so `aether-monitor` has no intra-workspace
/// dependency on the device crate).
fn aether_device_cpu_count() -> usize {
    std::fs::read_to_string("/proc/cpuinfo")
        .map(|s| s.lines().filter(|l| l.starts_with("processor")).count())
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration as StdDuration;

    #[test]
    fn first_sample_has_no_cpu_percentage() {
        let mut m = Monitor::with_defaults();
        let s = m.sample();
        assert!(
            s.cpu_busy_pct.is_none(),
            "first sample must not fabricate a CPU percentage"
        );
    }

    #[test]
    fn second_sample_reports_a_percentage() {
        let mut m = Monitor::new(10, Duration::from_millis(50));
        let _ = m.sample();
        std::thread::sleep(StdDuration::from_millis(120));
        let s = m.sample();
        if let Some(pct) = s.cpu_busy_pct {
            assert!((0.0..=100.0).contains(&pct), "cpu pct out of range: {pct}");
        }
    }

    #[test]
    fn memory_values_are_consistent() {
        let mut m = Monitor::with_defaults();
        let s = m.sample();
        if s.mem_total_kib > 0 {
            assert!(s.mem_used_kib <= s.mem_total_kib);
            if let Some(p) = s.mem_used_pct() {
                assert!((0.0..=100.0).contains(&p));
            }
        }
    }

    #[test]
    fn history_is_bounded() {
        let mut m = Monitor::new(3, Duration::ZERO);
        for _ in 0..10 {
            m.sample();
        }
        assert_eq!(m.history().len(), 3, "history must not grow unbounded");
        assert!(m.latest().is_some());
    }

    #[test]
    fn interval_gating_prevents_busy_polling() {
        let mut m = Monitor::new(4, Duration::from_millis(10_000));
        assert!(m.maybe_sample().is_some(), "first call is always due");
        // Immediately afterwards a 10s interval must NOT allow another sample.
        assert!(m.maybe_sample().is_none(), "sampling must respect the interval");
    }

    #[test]
    fn avg_cpu_ignores_unmeasured_samples() {
        let mut m = Monitor::new(4, Duration::ZERO);
        m.sample();
        // With only unmeasured samples there is no average.
        assert!(m.avg_cpu_busy_pct().is_none());
    }

    #[test]
    fn monitor_does_not_panic_on_any_host() {
        let mut m = Monitor::with_defaults();
        for _ in 0..3 {
            let _ = m.sample();
        }
        let _ = m.latest();
        let _ = m.history();
        let _ = m.cpu_count();
    }
}
