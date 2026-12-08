//! Aether-EdgeOS configuration model.
//!
//! Design goals:
//! * **Every value has a documented default** — a missing or partial file
//!   must never prevent the system from starting.
//! * **Validation is explicit** and returns actionable errors.
//! * **No heavyweight dependency** — the format is a small, flat
//!   `key = value` file, which keeps both the binary and the parser tiny.
//!
//! The parser is intentionally simple: sections via `[name]`, `key = value`
//! pairs, `#` comments. That is enough for the current configuration surface
//! and avoids pulling `toml`/`serde` into the boot path.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

use std::collections::BTreeMap;
use std::fmt;
use std::path::{Path, PathBuf};

use aether_common::{AetherError, Result};

/// Default location of the main configuration file.
pub const DEFAULT_PATH: &str = "/etc/aether/aether.conf";

/// Configuration for the system monitor sampling behaviour.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MonitorConfig {
    /// Sampling interval in milliseconds. Must be > 0 and <= 5000.
    pub interval_ms: u64,
    /// Number of samples retained per series for history/trends.
    pub history_len: usize,
    /// Whether to collect per-process CPU data (more expensive).
    pub per_process: bool,
}

impl Default for MonitorConfig {
    fn default() -> Self {
        Self {
            // 1 Hz is enough for a status UI and costs almost no CPU.
            interval_ms: 1000,
            history_len: 60,
            per_process: false,
        }
    }
}

/// Configuration for the runtime/process supervisor.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RuntimeConfig {
    /// Maximum number of concurrently supervised services.
    pub max_services: usize,
    /// Seconds between health checks of a service.
    pub healthcheck_secs: u64,
    /// Consecutive failed health checks before a restart is attempted.
    pub restart_threshold: u32,
    /// Backoff base in milliseconds before restarting a failed service.
    pub restart_backoff_ms: u64,
}

impl Default for RuntimeConfig {
    fn default() -> Self {
        Self {
            max_services: 64,
            healthcheck_secs: 10,
            restart_threshold: 3,
            restart_backoff_ms: 500,
        }
    }
}

/// Configuration for the IPC layer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IpcConfig {
    /// Path of the daemon's control socket.
    pub socket_path: PathBuf,
    /// Default per-request timeout in milliseconds.
    pub request_timeout_ms: u64,
    /// Maximum accepted request payload size in bytes.
    pub max_request_bytes: usize,
    /// Maximum concurrent clients.
    pub max_clients: usize,
}

impl Default for IpcConfig {
    fn default() -> Self {
        Self {
            socket_path: PathBuf::from(aether_common::CONTROL_SOCKET),
            request_timeout_ms: 2000,
            max_request_bytes: 64 * 1024,
            max_clients: 16,
        }
    }
}

/// Configuration for the terminal UI.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TuiConfig {
    /// Default page to open.
    pub start_page: String,
    /// Whether to auto-refresh panels from the daemon.
    pub auto_refresh: bool,
    /// UI refresh interval in milliseconds.
    pub refresh_ms: u64,
}

impl Default for TuiConfig {
    fn default() -> Self {
        Self {
            start_page: "dashboard".to_owned(),
            auto_refresh: true,
            refresh_ms: 500,
        }
    }
}

/// Complete Aether configuration.
///
/// `Default` is implemented manually below so that every sub-struct's default
/// is applied explicitly and stays visible in one place.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Config {
    /// Monitor settings.
    pub monitor: MonitorConfig,
    /// Runtime settings.
    pub runtime: RuntimeConfig,
    /// IPC settings.
    pub ipc: IpcConfig,
    /// TUI settings.
    pub tui: TuiConfig,
}

/// Returns `Config` with all defaults applied.
impl Default for Config {    fn default() -> Self {
        Self {
            monitor: MonitorConfig::default(),
            runtime: RuntimeConfig::default(),
            ipc: IpcConfig::default(),
            tui: TuiConfig::default(),
        }
    }
}

impl Config {
    /// Parses configuration text on top of the defaults.
    ///
    /// Unknown keys are collected but not fatal: forward compatibility lets a
    /// newer config file be used with an older daemon.
    pub fn parse(text: &str) -> Result<Self> {
        let mut cfg = Config::default();
        let mut section = String::new();
        let mut unknown = Vec::new();

        for (lineno, raw) in text.lines().enumerate() {
            let lineno = lineno + 1;
            let line = raw.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            if line.starts_with('[') {
                let Some(end) = line.find(']') else {
                    return Err(AetherError::config(format!(
                        "line {lineno}: unterminated section header"
                    )));
                };
                section = line[1..end].trim().to_ascii_lowercase();
                continue;
            }
            let Some((k, v)) = line.split_once('=') else {
                return Err(AetherError::config(format!(
                    "line {lineno}: expected `key = value`"
                )));
            };
            let key = k.trim().to_ascii_lowercase();
            let val = v.trim().trim_matches('"');

            if !apply(&mut cfg, &section, &key, val)? {
                unknown.push(format!("{section}.{key}"));
            }
        }

        cfg.validate()?;
        if !unknown.is_empty() {
            // Not an error; record via the returned config's caller if needed.
            eprintln!("warning: unknown configuration keys ignored: {}", unknown.join(", "));
        }
        Ok(cfg)
    }

    /// Loads from a file, falling back to defaults if the file is absent.
    pub fn load_or_default(path: &Path) -> Result<Self> {
        match std::fs::read_to_string(path) {
            Ok(text) => Self::parse(&text),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                eprintln!("note: {path:?} not found, using built-in defaults");
                Ok(Self::default())
            }
            Err(e) => Err(AetherError::config(format!(
                "cannot read configuration {path:?}: {e}"
            ))),
        }
    }

    /// Validates all fields, returning the first problem found.
    pub fn validate(&self) -> Result<()> {
        let m = &self.monitor;
        if m.interval_ms == 0 {
            return Err(AetherError::config("monitor.interval_ms must be > 0"));
        }
        if m.interval_ms > 5_000 {
            return Err(AetherError::config(
                "monitor.interval_ms must be <= 5000 (monitoring must not busy-loop)",
            ));
        }
        if m.history_len == 0 || m.history_len > 4096 {
            return Err(AetherError::config("monitor.history_len must be 1..=4096"));
        }

        let r = &self.runtime;
        if r.max_services == 0 || r.max_services > 1024 {
            return Err(AetherError::config("runtime.max_services must be 1..=1024"));
        }
        if r.healthcheck_secs == 0 {
            return Err(AetherError::config("runtime.healthcheck_secs must be > 0"));
        }
        if r.restart_threshold == 0 {
            return Err(AetherError::config("runtime.restart_threshold must be > 0"));
        }

        let i = &self.ipc;
        if i.socket_path.as_os_str().is_empty() {
            return Err(AetherError::config("ipc.socket_path must not be empty"));
        }
        if i.request_timeout_ms == 0 || i.request_timeout_ms > 60_000 {
            return Err(AetherError::config("ipc.request_timeout_ms must be 1..=60000"));
        }
        if i.max_request_bytes == 0 || i.max_request_bytes > 4 * 1024 * 1024 {
            return Err(AetherError::config("ipc.max_request_bytes must be 1..=4194304"));
        }
        if i.max_clients == 0 || i.max_clients > 256 {
            return Err(AetherError::config("ipc.max_clients must be 1..=256"));
        }

        let t = &self.tui;
        if t.refresh_ms == 0 || t.refresh_ms > 10_000 {
            return Err(AetherError::config("tui.refresh_ms must be 1..=10000"));
        }
        Ok(())
    }

    /// Renders the effective configuration back to text (for `--dump-config`).
    #[must_use]
    pub fn to_text(&self) -> String {
        let mut out = String::new();
        out.push_str("[monitor]\n");
        out.push_str(&format!("interval_ms = {}\n", self.monitor.interval_ms));
        out.push_str(&format!("history_len = {}\n", self.monitor.history_len));
        out.push_str(&format!("per_process = {}\n", self.monitor.per_process));
        out.push_str("\n[runtime]\n");
        out.push_str(&format!("max_services = {}\n", self.runtime.max_services));
        out.push_str(&format!("healthcheck_secs = {}\n", self.runtime.healthcheck_secs));
        out.push_str(&format!("restart_threshold = {}\n", self.runtime.restart_threshold));
        out.push_str(&format!("restart_backoff_ms = {}\n", self.runtime.restart_backoff_ms));
        out.push_str("\n[ipc]\n");
        out.push_str(&format!("socket_path = {}\n", self.ipc.socket_path.display()));
        out.push_str(&format!("request_timeout_ms = {}\n", self.ipc.request_timeout_ms));
        out.push_str(&format!("max_request_bytes = {}\n", self.ipc.max_request_bytes));
        out.push_str(&format!("max_clients = {}\n", self.ipc.max_clients));
        out.push_str("\n[tui]\n");
        out.push_str(&format!("start_page = {}\n", self.tui.start_page));
        out.push_str(&format!("auto_refresh = {}\n", self.tui.auto_refresh));
        out.push_str(&format!("refresh_ms = {}\n", self.tui.refresh_ms));
        out
    }
}

/// Applies one key/value. Returns `false` if the key is unknown.
fn apply(cfg: &mut Config, section: &str, key: &str, val: &str) -> Result<bool> {
    let bad = |what: &str| AetherError::config(format!("{section}.{key}: invalid {what} `{val}`"));
    match (section, key) {
        ("monitor", "interval_ms") => cfg.monitor.interval_ms = val.parse().map_err(|_| bad("number"))?,
        ("monitor", "history_len") => cfg.monitor.history_len = val.parse().map_err(|_| bad("number"))?,
        ("monitor", "per_process") => cfg.monitor.per_process = parse_bool(val).ok_or_else(|| bad("bool"))?,

        ("runtime", "max_services") => cfg.runtime.max_services = val.parse().map_err(|_| bad("number"))?,
        ("runtime", "healthcheck_secs") => cfg.runtime.healthcheck_secs = val.parse().map_err(|_| bad("number"))?,
        ("runtime", "restart_threshold") => cfg.runtime.restart_threshold = val.parse().map_err(|_| bad("number"))?,
        ("runtime", "restart_backoff_ms") => cfg.runtime.restart_backoff_ms = val.parse().map_err(|_| bad("number"))?,

        ("ipc", "socket_path") => cfg.ipc.socket_path = PathBuf::from(val),
        ("ipc", "request_timeout_ms") => cfg.ipc.request_timeout_ms = val.parse().map_err(|_| bad("number"))?,
        ("ipc", "max_request_bytes") => cfg.ipc.max_request_bytes = val.parse().map_err(|_| bad("number"))?,
        ("ipc", "max_clients") => cfg.ipc.max_clients = val.parse().map_err(|_| bad("number"))?,

        ("tui", "start_page") => cfg.tui.start_page = val.to_owned(),
        ("tui", "auto_refresh") => cfg.tui.auto_refresh = parse_bool(val).ok_or_else(|| bad("bool"))?,
        ("tui", "refresh_ms") => cfg.tui.refresh_ms = val.parse().map_err(|_| bad("number"))?,

        _ => return Ok(false),
    }
    Ok(true)
}

fn parse_bool(v: &str) -> Option<bool> {
    match v.to_ascii_lowercase().as_str() {
        "1" | "true" | "yes" | "on" => Some(true),
        "0" | "false" | "no" | "off" => Some(false),
        _ => None,
    }
}

/// A parsed config plus the provenance of each value, for diagnostics.
#[derive(Debug, Default)]
pub struct ConfigProvenance {
    /// key -> source ("default" | file path)
    pub sources: BTreeMap<String, String>,
}

impl fmt::Display for ConfigProvenance {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (k, v) in &self.sources {
            writeln!(f, "{k} <- {v}")?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_are_valid() {
        Config::default().validate().expect("defaults must validate");
    }

    #[test]
    fn default_sampling_is_low_frequency() {
        // Guard against someone "optimising" the monitor into a busy loop.
        let c = Config::default();
        assert!(c.monitor.interval_ms >= 250, "monitor interval must not be a busy loop");
    }

    #[test]
    fn parse_overrides_only_given_keys() {
        let text = "[monitor]\ninterval_ms = 2000\n";
        let c = Config::parse(text).unwrap();
        assert_eq!(c.monitor.interval_ms, 2000);
        // untouched values keep defaults
        assert_eq!(c.monitor.history_len, MonitorConfig::default().history_len);
        assert_eq!(c.tui.refresh_ms, TuiConfig::default().refresh_ms);
    }

    #[test]
    fn parse_rejects_malformed_lines() {
        assert!(Config::parse("this is not valid").is_err());
        assert!(Config::parse("[monitor\ninterval_ms = 1").is_err());
    }

    #[test]
    fn validation_catches_out_of_range() {
        let mut c = Config::default();
        c.monitor.interval_ms = 0;
        assert!(c.validate().is_err());

        let mut c = Config::default();
        c.monitor.interval_ms = 100_000; // would busy-loop
        assert!(c.validate().is_err());

        let mut c = Config::default();
        c.ipc.max_clients = 0;
        assert!(c.validate().is_err());

        let mut c = Config::default();
        c.runtime.healthcheck_secs = 0;
        assert!(c.validate().is_err());
    }

    #[test]
    fn unknown_keys_warn_but_do_not_fail() {
        let c = Config::parse("[monitor]\ninterval_ms = 1500\nfuture_option = 7\n").unwrap();
        assert_eq!(c.monitor.interval_ms, 1500);
    }

    #[test]
    fn roundtrip_through_text() {
        let c = Config::default();
        let text = c.to_text();
        let c2 = Config::parse(&text).unwrap();
        assert_eq!(c, c2);
    }

    #[test]
    fn bool_parsing() {
        for t in ["1", "true", "YES", "on"] {
            assert_eq!(parse_bool(t), Some(true));
        }
        for f in ["0", "false", "No", "off"] {
            assert_eq!(parse_bool(f), Some(false));
        }
        assert_eq!(parse_bool("maybe"), None);
    }
}
