//! Minimal time helpers.
//!
//! Uses `CLOCK_MONOTONIC` for durations so that wall-clock jumps (NTP,
//! settimeofday) cannot make a timeout behave incorrectly.

use core::fmt;
use std::time::{Duration as StdDuration, Instant as StdInstant, SystemTime, UNIX_EPOCH};

/// A monotonic duration wrapper with millisecond-based display.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct Duration(pub StdDuration);

impl Duration {
    /// Zero duration.
    pub const ZERO: Self = Self(StdDuration::ZERO);

    /// Constructs from milliseconds.
    #[must_use]
    pub const fn from_millis(ms: u64) -> Self {
        Self(StdDuration::from_millis(ms))
    }

    /// Constructs from microseconds.
    #[must_use]
    pub const fn from_micros(us: u64) -> Self {
        Self(StdDuration::from_micros(us))
    }

    /// Total milliseconds.
    #[must_use]
    pub const fn as_millis(self) -> u128 {
        self.0.as_millis()
    }

    /// Total microseconds.
    #[must_use]
    pub const fn as_micros(self) -> u128 {
        self.0.as_micros()
    }

    /// A compact human form (`12.3ms`, `1.20s`).
    #[must_use]
    pub fn human(self) -> String {
        let us = self.as_micros();
        if us < 1_000 {
            format!("{us}µs")
        } else if us < 1_000_000 {
            format!("{:.1}ms", us as f64 / 1_000.0)
        } else {
            format!("{:.2}s", us as f64 / 1_000_000.0)
        }
    }
}

impl fmt::Display for Duration {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.human())
    }
}

impl From<StdDuration> for Duration {
    fn from(d: StdDuration) -> Self {
        Self(d)
    }
}

impl From<Duration> for StdDuration {
    fn from(d: Duration) -> Self {
        d.0
    }
}

/// A monotonic instant.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Instant(pub StdInstant);

impl Instant {
    /// Current monotonic instant.
    #[must_use]
    pub fn now() -> Self {
        Self(StdInstant::now())
    }

    /// Elapsed time since this instant.
    #[must_use]
    pub fn elapsed(self) -> Duration {
        Duration(self.0.elapsed())
    }

    /// Difference from an earlier instant (`self - earlier`).
    #[must_use]
    pub fn since(self, earlier: Self) -> Duration {
        Duration(self.0.duration_since(earlier.0))
    }
}

/// Wall-clock timestamp (seconds + nanos since the Unix epoch).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Default)]
pub struct Timestamp {
    /// Seconds since 1970-01-01T00:00:00Z.
    pub secs: i64,
    /// Nanosecond component.
    pub nanos: u32,
}

impl Timestamp {
    /// Current wall-clock time, saturating to the epoch on clock errors.
    #[must_use]
    pub fn now() -> Self {
        match SystemTime::now().duration_since(UNIX_EPOCH) {
            Ok(d) => Self { secs: d.as_secs() as i64, nanos: d.subsec_nanos() },
            Err(_) => Self::default(),
        }
    }

    /// RFC3339-ish UTC rendering: `YYYY-MM-DDTHH:MM:SSZ`.
    ///
    /// Implemented locally to avoid a `chrono`/`time` dependency.
    #[must_use]
    pub fn rfc3339(self) -> String {
        let (days, rem) = (self.secs.div_euclid(86_400), self.secs.rem_euclid(86_400));
        let (h, m, s) = (rem / 3600, (rem % 3600) / 60, rem % 60);
        let (y, mo, d) = civil_from_days(days);
        format!("{y:04}-{mo:02}-{d:02}T{h:02}:{m:02}:{s:02}Z")
    }

    /// Milliseconds since the epoch (useful for compact logging).
    #[must_use]
    pub const fn as_millis(self) -> i128 {
        self.secs as i128 * 1000 + (self.nanos as i128 / 1_000_000)
    }
}

impl fmt::Display for Timestamp {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.rfc3339())
    }
}

/// Converts days-since-epoch to a civil date (Howard Hinnant's algorithm).
fn civil_from_days(z: i64) -> (i64, u32, u32) {
    let z = z + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u64; // [0, 146096]
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365; // [0, 399]
    let y = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100); // [0, 365]
    let mp = (5 * doy + 2) / 153; // [0, 11]
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32; // [1, 31]
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32; // [1, 12]
    (if m <= 2 { y + 1 } else { y }, m, d)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn epoch_formats_correctly() {
        assert_eq!(Timestamp { secs: 0, nanos: 0 }.rfc3339(), "1970-01-01T00:00:00Z");
    }

    #[test]
    fn known_timestamp() {
        // 2026-12-02T00:00:00Z == 1796169600 (verified against .NET DateTimeOffset)
        let t = Timestamp { secs: 1_796_169_600, nanos: 0 };
        assert_eq!(t.rfc3339(), "2026-12-02T00:00:00Z");
    }

    #[test]
    fn leap_day_handling() {
        // 2024-02-29T12:00:00Z
        let t = Timestamp { secs: 1_709_208_000, nanos: 0 };
        assert_eq!(t.rfc3339(), "2024-02-29T12:00:00Z");
    }

    #[test]
    fn duration_human() {
        assert_eq!(Duration::from_micros(500).human(), "500µs");
        assert_eq!(Duration::from_micros(1_500).human(), "1.5ms");
        assert_eq!(Duration::from_micros(2_000_000).human(), "2.00s");
    }

    #[test]
    fn instant_monotonic() {
        let a = Instant::now();
        std::thread::sleep(StdDuration::from_millis(5));
        let b = Instant::now();
        assert!(b.since(a).as_micros() >= 4_000);
    }
}
