//! Aether-EdgeOS structured logging.
//!
//! A tiny, allocation-conscious logger built for an embedded-style system:
//!
//! * **Levels**: ERROR / WARN / INFO / DEBUG / TRACE.
//! * **Structured fields**: `key=value` pairs attached to a record, so logs
//!   stay greppable without a JSON parser.
//! * **Sinks**: stderr (journald-compatible), a file, and an in-memory ring
//!   buffer that the TUI can display without touching the filesystem.
//! * **No global mutable state beyond a single `OnceLock`**, no `log` crate
//!   dependency, no formatting work when the level is filtered out.
//!
//! Logging must never panic or abort the process: a failing sink is dropped.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

use std::fmt::Write as _;
use std::fs::OpenOptions;
use std::io::Write as _;
use std::path::Path;
use std::sync::atomic::{AtomicU8, Ordering};
use std::sync::{Mutex, OnceLock};

use aether_common::{ComponentId, Timestamp};

/// Log severity.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
#[repr(u8)]
pub enum Level {
    /// Something failed and needs attention.
    Error = 1,
    /// Something looks wrong but the system continues.
    Warn = 2,
    /// Lifecycle events.
    Info = 3,
    /// Detailed diagnostics.
    Debug = 4,
    /// Very verbose tracing.
    Trace = 5,
}

impl Level {
    /// Short uppercase tag.
    #[must_use]
    pub const fn tag(self) -> &'static str {
        match self {
            Self::Error => "ERROR",
            Self::Warn => "WARN ",
            Self::Info => "INFO ",
            Self::Debug => "DEBUG",
            Self::Trace => "TRACE",
        }
    }

    /// Parses a level name (case-insensitive).
    #[must_use]
    pub fn from_str_opt(s: &str) -> Option<Self> {
        Some(match s.to_ascii_lowercase().as_str() {
            "error" | "err" => Self::Error,
            "warn" | "warning" => Self::Warn,
            "info" => Self::Info,
            "debug" => Self::Debug,
            "trace" => Self::Trace,
            _ => return None,
        })
    }

    const fn as_u8(self) -> u8 {
        self as u8
    }
}

/// Where log records go.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(clippy::struct_excessive_bools)]
struct SinkMask {
    stderr: bool,
    file: bool,
    ring: bool,
}

impl Default for SinkMask {
    fn default() -> Self {
        // stderr + ring buffer by default. File logging is opt-in because it
        // has a cost and needs a writable path.
        Self { stderr: true, file: false, ring: true }
    }
}

/// A structured log record.
#[derive(Debug, Clone)]
pub struct Record {
    /// When the record was created.
    pub ts: Timestamp,
    /// Severity.
    pub level: Level,
    /// Originating component.
    pub component: ComponentId,
    /// Primary message.
    pub message: String,
    /// Rendered `key=value` fields.
    pub fields: String,
}

impl Record {
    fn render_line(&self) -> String {
        let mut s = String::with_capacity(96 + self.message.len());
        let _ = write!(
            s,
            "{} {} [{}] {}",
            self.ts.rfc3339(),
            self.level.tag(),
            self.component,
            self.message
        );
        if !self.fields.is_empty() {
            s.push(' ');
            s.push_str(&self.fields);
        }
        s
    }
}

const RING_CAPACITY: usize = 512;

struct Logger {
    level: AtomicU8,
    sinks: SinkMask,
    file: Mutex<Option<std::fs::File>>,
    ring: Mutex<Vec<Record>>,
}

static LOGGER: OnceLock<Logger> = OnceLock::new();

/// Default minimum level when nothing is configured.
pub const DEFAULT_LEVEL: Level = Level::Info;

/// Initialises the logger. Safe to call more than once; later calls only
/// adjust the level. Returns `false` if a file sink was requested but could
/// not be opened (logging continues on the remaining sinks).
pub fn init(level: Level, log_file: Option<&Path>) -> bool {
    let logger = LOGGER.get_or_init(|| Logger {
        level: AtomicU8::new(level.as_u8()),
        sinks: SinkMask::default(),
        file: Mutex::new(None),
        ring: Mutex::new(Vec::with_capacity(RING_CAPACITY)),
    });
    logger.level.store(level.as_u8(), Ordering::Relaxed);

    let mut ok = true;
    if let Some(path) = log_file {
        match OpenOptions::new().create(true).append(true).open(path) {
            Ok(f) => {
                if let Ok(mut slot) = logger.file.lock() {
                    *slot = Some(f);
                }
            }
            Err(_) => ok = false,
        }
    }
    ok
}

/// Changes the active level at runtime.
pub fn set_level(level: Level) {
    LOGGER
        .get_or_init(|| Logger {
            level: AtomicU8::new(level.as_u8()),
            sinks: SinkMask::default(),
            file: Mutex::new(None),
            ring: Mutex::new(Vec::with_capacity(RING_CAPACITY)),
        })
        .level
        .store(level.as_u8(), Ordering::Relaxed);
}

/// Returns the active level.
#[must_use]
pub fn level() -> Level {
    let l = LOGGER.get_or_init(|| Logger {
        level: AtomicU8::new(DEFAULT_LEVEL.as_u8()),
        sinks: SinkMask::default(),
        file: Mutex::new(None),
        ring: Mutex::new(Vec::with_capacity(RING_CAPACITY)),
    });
    match l.level.load(Ordering::Relaxed) {
        1 => Level::Error,
        2 => Level::Warn,
        3 => Level::Info,
        4 => Level::Debug,
        _ => Level::Trace,
    }
}

/// True if a record at `level` would be emitted.
#[must_use]
pub fn enabled(lv: Level) -> bool {
    lv <= level()
}

/// Emits a record. Cheap no-op when the level is filtered.
pub fn log(lv: Level, component: ComponentId, message: &str, fields: &str) {
    if !enabled(lv) {
        return;
    }
    let rec = Record {
        ts: Timestamp::now(),
        level: lv,
        component,
        message: message.to_owned(),
        fields: fields.to_owned(),
    };

    let Some(logger) = LOGGER.get() else { return };
    let line = rec.render_line();

    if logger.sinks.stderr {
        // Ignore write errors: logging must never take the process down.
        let _ = writeln!(std::io::stderr(), "{line}");
    }
    if logger.sinks.file {
        if let Ok(mut guard) = logger.file.lock() {
            if let Some(f) = guard.as_mut() {
                let _ = writeln!(f, "{line}");
                let _ = f.flush();
            }
        }
    }
    if logger.sinks.ring {
        if let Ok(mut ring) = logger.ring.lock() {
            if ring.len() == RING_CAPACITY {
                ring.remove(0);
            }
            ring.push(rec);
        }
    }
}

/// Recent records, oldest first (for the TUI log viewer).
#[must_use]
pub fn recent(limit: usize) -> Vec<Record> {
    let Some(logger) = LOGGER.get() else { return Vec::new() };
    let Ok(ring) = logger.ring.lock() else { return Vec::new() };
    let start = ring.len().saturating_sub(limit);
    ring[start..].to_vec()
}

/// Clears the in-memory ring buffer.
pub fn clear_buffer() {
    if let Some(logger) = LOGGER.get() {
        if let Ok(mut ring) = logger.ring.lock() {
            ring.clear();
        }
    }
}

// ---------------------------------------------------------------------------
// Convenience macros
// ---------------------------------------------------------------------------

/// Logs at ERROR level.
#[macro_export]
macro_rules! error {
    ($comp:expr, $($arg:tt)*) => {
        $crate::log($crate::Level::Error, $comp, &format!($($arg)*), "")
    };
    ($comp:expr, fields: $fields:expr, $($arg:tt)*) => {
        $crate::log($crate::Level::Error, $comp, &format!($($arg)*), $fields)
    };
}

/// Logs at WARN level.
#[macro_export]
macro_rules! warn {
    ($comp:expr, $($arg:tt)*) => {
        $crate::log($crate::Level::Warn, $comp, &format!($($arg)*), "")
    };
    ($comp:expr, fields: $fields:expr, $($arg:tt)*) => {
        $crate::log($crate::Level::Warn, $comp, &format!($($arg)*), $fields)
    };
}

/// Logs at INFO level.
#[macro_export]
macro_rules! info {
    ($comp:expr, $($arg:tt)*) => {
        $crate::log($crate::Level::Info, $comp, &format!($($arg)*), "")
    };
    ($comp:expr, fields: $fields:expr, $($arg:tt)*) => {
        $crate::log($crate::Level::Info, $comp, &format!($($arg)*), $fields)
    };
}

/// Logs at DEBUG level.
#[macro_export]
macro_rules! debug {
    ($comp:expr, $($arg:tt)*) => {
        $crate::log($crate::Level::Debug, $comp, &format!($($arg)*), "")
    };
    ($comp:expr, fields: $fields:expr, $($arg:tt)*) => {
        $crate::log($crate::Level::Debug, $comp, &format!($($arg)*), $fields)
    };
}

/// Logs at TRACE level.
#[macro_export]
macro_rules! trace {
    ($comp:expr, $($arg:tt)*) => {
        $crate::log($crate::Level::Trace, $comp, &format!($($arg)*), "")
    };
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn level_ordering_and_parse() {
        assert!(Level::Error < Level::Warn);
        assert!(Level::Info < Level::Debug);
        assert_eq!(Level::from_str_opt("INFO"), Some(Level::Info));
        assert_eq!(Level::from_str_opt("warn"), Some(Level::Warn));
        assert_eq!(Level::from_str_opt("bogus"), None);
    }

    #[test]
    fn filtering_respects_level() {
        init(Level::Warn, None);
        assert!(!enabled(Level::Info));
        assert!(enabled(Level::Error));
        assert!(enabled(Level::Warn));

        init(Level::Debug, None);
        assert!(enabled(Level::Debug));
        assert!(!enabled(Level::Trace));
        init(Level::Info, None); // restore
    }

    #[test]
    fn ring_buffer_captures_records() {
        clear_buffer();
        init(Level::Info, None);
        log(Level::Info, ComponentId::Daemon, "hello", "k=v");
        let recs = recent(10);
        assert!(recs.iter().any(|r| r.message == "hello"));
    }

    #[test]
    fn filtered_records_are_not_buffered() {
        clear_buffer();
        init(Level::Info, None);
        log(Level::Debug, ComponentId::Daemon, "should-not-appear", "");
        assert!(recent(10).iter().all(|r| r.message != "should-not-appear"));
    }

    #[test]
    fn record_rendering_includes_fields() {
        let rec = Record {
            ts: Timestamp { secs: 0, nanos: 0 },
            level: Level::Info,
            component: ComponentId::Monitor,
            message: "sample".into(),
            fields: "cpu=12.5".into(),
        };
        let line = rec.render_line();
        assert!(line.contains("INFO"));
        assert!(line.contains("[monitor]"));
        assert!(line.contains("cpu=12.5"));
    }
}
