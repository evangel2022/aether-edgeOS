//! Aether-EdgeOS runtime: process inspection and service supervision.
//!
//! ## Design
//!
//! * **Process inspection** reads `/proc/<pid>/{stat,status,cmdline}`. It is
//!   read-only, unprivileged and tolerant of processes exiting mid-scan.
//! * **Service supervision** manages a small fixed set of named units. A unit
//!   is a command plus policy (restart on failure, health check interval).
//! * **A supervisor tick never blocks** on a child: it uses try-wait so a
//!   long-running service cannot stall the daemon's control loop.
//! * **Failure isolation**: a unit that fails does not affect other units. The
//!   supervisor records the failure and applies bounded exponential backoff
//!   instead of restarting in a tight loop (which would burn CPU —— directly
//!   against the "responsiveness first" requirement).

#![forbid(unsafe_code)]
#![warn(missing_docs)]

use std::collections::BTreeMap;
use std::io::Read as _;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::{Duration as StdDuration, Instant as StdInstant};

use aether_common::{AetherError, ComponentId, Result, ServiceName};

// ===========================================================================
// Process inspection
// ===========================================================================

/// A single process entry from `/proc`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProcessInfo {
    /// Process id.
    pub pid: u32,
    /// Parent process id.
    pub ppid: u32,
    /// Command name (comm, max 15 chars in the kernel).
    pub name: String,
    /// Full command line, if readable.
    pub cmdline: String,
    /// Resident set size in KiB (0 if unavailable).
    pub rss_kib: u64,
    /// Owner uid.
    pub uid: u32,
    /// Process state character (`R`, `S`, `D`, `Z`, `T`, ...).
    pub state: char,
}

/// Parses `/proc/<pid>/stat` for pid/comm/ppid/state.
///
/// The `comm` field is wrapped in parentheses and may itself contain spaces
/// and parentheses, so we split on the **last** `)` rather than on spaces.
fn parse_stat(pid: u32, raw: &str) -> Option<(u32, char, String)> {
    let open = raw.find('(')?;
    let close = raw.rfind(')')?;
    if close <= open {
        return None;
    }
    let name = raw[open + 1..close].to_owned();
    let rest: Vec<&str> = raw[close + 1..].split_whitespace().collect();
    // rest[0] = state, rest[1] = ppid
    let state = rest.first().and_then(|s| s.chars().next()).unwrap_or('?');
    let ppid: u32 = rest.get(1).and_then(|s| s.parse().ok()).unwrap_or(0);
    let _ = pid;
    Some((ppid, state, name))
}

/// Reads RSS (VmRSS) and uid (Uid) from `/proc/<pid>/status`.
fn parse_status(raw: &str) -> (u64, u32) {
    let mut rss = 0u64;
    let mut uid = u32::MAX;
    for line in raw.lines() {
        if let Some(v) = line.strip_prefix("VmRSS:") {
            rss = v.split_whitespace().next().and_then(|s| s.parse().ok()).unwrap_or(0);
        } else if let Some(v) = line.strip_prefix("Uid:") {
            // Uid: real effective saved fs
            uid = v.split_whitespace().next().and_then(|s| s.parse().ok()).unwrap_or(u32::MAX);
        }
    }
    (rss, uid)
}

/// Reads the NUL-separated cmdline.
fn parse_cmdline(raw: &[u8]) -> String {
    raw.split(|b| *b == 0)
        .filter(|s| !s.is_empty())
        .map(|s| String::from_utf8_lossy(s).into_owned())
        .collect::<Vec<_>>()
        .join(" ")
}

/// Lists processes, sorted by pid. Processes that vanish during the scan are
/// silently skipped.
#[must_use]
pub fn list_processes(limit: usize) -> Vec<ProcessInfo> {
    let mut out = Vec::new();
    let Ok(entries) = std::fs::read_dir("/proc") else { return out };

    for entry in entries.flatten() {
        let fname = entry.file_name();
        let Some(name) = fname.to_str() else { continue };
        let Ok(pid) = name.parse::<u32>() else { continue };
        if pid == 0 {
            continue;
        }
        let dir = entry.path();

        let Ok(stat_raw) = std::fs::read_to_string(dir.join("stat")) else { continue };
        let Some((ppid, state, cname)) = parse_stat(pid, &stat_raw) else { continue };

        let (rss, uid) = match std::fs::read_to_string(dir.join("status")) {
            Ok(s) => parse_status(&s),
            Err(_) => (0, u32::MAX),
        };

        let cmdline = std::fs::File::open(dir.join("cmdline"))
            .and_then(|mut f| {
                let mut b = Vec::new();
                f.read_to_end(&mut b)?;
                Ok(b)
            })
            .map(|b| parse_cmdline(&b))
            .unwrap_or_default();

        out.push(ProcessInfo { pid, ppid, name: cname, cmdline, rss_kib: rss, uid, state });

        if out.len() >= limit.saturating_add(1) {
            break;
        }
    }
    out.sort_by_key(|p| p.pid);
    out.truncate(limit);
    out
}

/// Looks up a single process.
#[must_use]
pub fn process(pid: u32) -> Option<ProcessInfo> {
    list_processes(usize::MAX).into_iter().find(|p| p.pid == pid)
}

// ===========================================================================
// Service supervision
// ===========================================================================

/// Lifecycle state of a supervised unit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ServiceState {
    /// Known but not running.
    Stopped,
    /// Spawned and believed to be running.
    Running,
    /// Exited non-zero and pending restart.
    Failed,
    /// Supervisor is backing off before a restart.
    BackingOff,
    /// Explicitly disabled; will not be auto-started.
    Disabled,
}

impl ServiceState {
    /// Short label for the UI.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Stopped => "stopped",
            Self::Running => "running",
            Self::Failed => "failed",
            Self::BackingOff => "backing-off",
            Self::Disabled => "disabled",
        }
    }
}

/// Policy for one unit.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnitSpec {
    /// Unit name.
    pub name: ServiceName,
    /// Executable (absolute path).
    pub program: PathBuf,
    /// Arguments.
    pub args: Vec<String>,
    /// Restart automatically when the process exits non-zero.
    pub restart_on_failure: bool,
    /// Maximum restart attempts before giving up.
    pub max_restarts: u32,
}

impl UnitSpec {
    /// Builds a unit with restart-on-failure and a sane restart cap.
    #[must_use]
    pub fn new(name: ServiceName, program: impl Into<PathBuf>) -> Self {
        Self {
            name,
            program: program.into(),
            args: Vec::new(),
            restart_on_failure: true,
            max_restarts: 5,
        }
    }

    /// Adds an argument.
    #[must_use]
    pub fn arg(mut self, a: impl Into<String>) -> Self {
        self.args.push(a.into());
        self
    }
}

/// Public view of a unit, safe to serialise to the UI.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ServiceStatus {
    /// Name.
    pub name: ServiceName,
    /// State.
    pub state: ServiceState,
    /// OS pid when running.
    pub pid: Option<u32>,
    /// Number of restarts performed.
    pub restarts: u32,
    /// Last exit code, if any.
    pub last_exit: Option<i32>,
    /// Human-readable detail (last error).
    pub detail: String,
}

struct Unit {
    spec: UnitSpec,
    child: Option<Child>,
    state: ServiceState,
    restarts: u32,
    last_exit: Option<i32>,
    detail: String,
    next_attempt: Option<StdInstant>,
    backoff_ms: u64,
}

/// Result of [`Supervisor::tick`].
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct TickReport {
    /// Units whose state changed during this tick.
    pub changed: Vec<ServiceName>,
}

/// Supervises a bounded set of units.
pub struct Supervisor {
    units: BTreeMap<ServiceName, Unit>,
    max_services: usize,
    base_backoff_ms: u64,
    max_backoff_ms: u64,
}

impl Supervisor {
    /// Creates a supervisor.
    #[must_use]
    pub fn new(max_services: usize, base_backoff_ms: u64) -> Self {
        Self {
            units: BTreeMap::new(),
            max_services: max_services.max(1),
            base_backoff_ms: base_backoff_ms.max(50),
            max_backoff_ms: 30_000,
        }
    }

    /// Registers a unit (does not start it).
    pub fn register(&mut self, spec: UnitSpec) -> Result<()> {
        if self.units.contains_key(&spec.name) {
            return Err(AetherError::invalid(format!("unit '{}' already registered", spec.name)));
        }
        if self.units.len() >= self.max_services {
            return Err(AetherError::unavailable(format!(
                "unit limit reached ({})",
                self.max_services
            )));
        }
        let name = spec.name;
        self.units.insert(
            name,
            Unit {
                spec,
                child: None,
                state: ServiceState::Stopped,
                restarts: 0,
                last_exit: None,
                detail: String::new(),
                next_attempt: None,
                backoff_ms: self.base_backoff_ms,
            },
        );
        Ok(())
    }

    /// Lists unit statuses.
    #[must_use]
    pub fn statuses(&self) -> Vec<ServiceStatus> {
        self.units
            .values()
            .map(|u| ServiceStatus {
                name: u.spec.name,
                state: u.state,
                pid: u.child.as_ref().map(std::process::Child::id),
                restarts: u.restarts,
                last_exit: u.last_exit,
                detail: u.detail.clone(),
            })
            .collect()
    }

    /// Status of one unit.
    #[must_use]
    pub fn status(&self, name: &ServiceName) -> Option<ServiceStatus> {
        self.units.get(name).map(|u| ServiceStatus {
            name: u.spec.name,
            state: u.state,
            pid: u.child.as_ref().map(std::process::Child::id),
            restarts: u.restarts,
            last_exit: u.last_exit,
            detail: u.detail.clone(),
        })
    }

    /// Starts a unit.
    ///
    /// Spawns the child with stdout/stderr discarded by default so that a chatty
    /// service cannot fill the image; errors are surfaced through `detail`.
    pub fn start(&mut self, name: &ServiceName) -> Result<()> {
        let unit = self
            .units
            .get_mut(name)
            .ok_or_else(|| AetherError::not_found(format!("unknown unit '{name}'")))?;

        if matches!(unit.state, ServiceState::Running) {
            return Ok(()); // already running: idempotent
        }
        if unit.state == ServiceState::Disabled {
            return Err(AetherError::invalid(format!("unit '{name}' is disabled")));
        }

        match spawn(&unit.spec) {
            Ok(child) => {
                unit.child = Some(child);
                unit.state = ServiceState::Running;
                unit.detail.clear();
                unit.next_attempt = None;
                aether_logging::info!(ComponentId::Runtime, "unit {} started", name);
                Ok(())
            }
            Err(e) => {
                unit.state = ServiceState::Failed;
                unit.detail = e.full_message();
                aether_logging::error!(ComponentId::Runtime, "unit {} failed to start: {e}", name);
                Err(e)
            }
        }
    }

    /// Stops a unit: sends SIGTERM and reaps it.
    pub fn stop(&mut self, name: &ServiceName) -> Result<()> {
        let unit = self
            .units
            .get_mut(name)
            .ok_or_else(|| AetherError::not_found(format!("unknown unit '{name}'")))?;

        if let Some(child) = unit.child.as_mut() {
            let _ = child.kill();
            let _ = child.wait();
        }
        unit.child = None;
        if unit.state != ServiceState::Disabled {
            unit.state = ServiceState::Stopped;
        }
        unit.next_attempt = None;
        aether_logging::info!(ComponentId::Runtime, "unit {} stopped", name);
        Ok(())
    }

    /// Restarts a unit.
    pub fn restart(&mut self, name: &ServiceName) -> Result<()> {
        self.stop(name)?;
        self.start(name)
    }

    /// Marks a unit disabled (it will not be started or restarted).
    pub fn disable(&mut self, name: &ServiceName) -> Result<()> {
        let unit = self
            .units
            .get_mut(name)
            .ok_or_else(|| AetherError::not_found(format!("unknown unit '{name}'")))?;
        if let Some(child) = unit.child.as_mut() {
            let _ = child.kill();
            let _ = child.wait();
        }
        unit.child = None;
        unit.state = ServiceState::Disabled;
        Ok(())
    }

    /// One supervision step. Never blocks for long: uses `try_wait`.
    pub fn tick(&mut self) -> TickReport {
        let mut report = TickReport::default();
        let now = StdInstant::now();

        for unit in self.units.values_mut() {
            // 1. Reap a child that exited.
            if let Some(child) = unit.child.as_mut() {
                match child.try_wait() {
                    Ok(Some(status)) => {
                        let code = status.code();
                        unit.child = None;
                        unit.last_exit = code;
                        let failed = !status.success();
                        if failed && unit.spec.restart_on_failure {
                            if unit.restarts >= unit.spec.max_restarts {
                                unit.state = ServiceState::Failed;
                                unit.detail =
                                    format!("exceeded {} restarts (last exit {code:?})", unit.restarts);
                                aether_logging::error!(
                                    ComponentId::Runtime,
                                    "unit {} giving up after {} restarts",
                                    unit.spec.name,
                                    unit.restarts
                                );
                            } else {
                                unit.state = ServiceState::BackingOff;
                                unit.next_attempt = Some(now + StdDuration::from_millis(unit.backoff_ms));
                                unit.detail = format!("exited with {code:?}; retrying");
                            }
                        } else if failed {
                            unit.state = ServiceState::Failed;
                            unit.detail = format!("exited with {code:?}");
                        } else {
                            unit.state = ServiceState::Stopped;
                            unit.detail = "exited cleanly".to_owned();
                        }
                        report.changed.push(unit.spec.name);
                    }
                    Ok(None) => { /* still running */ }
                    Err(e) => {
                        unit.detail = format!("try_wait failed: {e}");
                    }
                }
            }

            // 2. Honour backoff, then restart.
            if unit.state == ServiceState::BackingOff {
                let due = unit.next_attempt.map(|t| now >= t).unwrap_or(true);
                if due {
                    unit.restarts = unit.restarts.saturating_add(1);
                    let backoff = unit.backoff_ms;
                    // exponential growth, capped
                    unit.backoff_ms = (backoff.saturating_mul(2)).min(self.max_backoff_ms);

                    match spawn(&unit.spec) {
                        Ok(child) => {
                            unit.child = Some(child);
                            unit.state = ServiceState::Running;
                            unit.detail = format!("restarted (attempt {})", unit.restarts);
                            unit.next_attempt = None;
                            unit.backoff_ms = self.base_backoff_ms;
                            report.changed.push(unit.spec.name);
                            aether_logging::info!(
                                ComponentId::Runtime,
                                "unit {} restarted (attempt {})",
                                unit.spec.name,
                                unit.restarts
                            );
                        }
                        Err(e) => {
                            unit.detail = format!("restart failed: {}", e.message());
                            unit.next_attempt = Some(now + StdDuration::from_millis(unit.backoff_ms));
                            unit.state = ServiceState::BackingOff;
                            report.changed.push(unit.spec.name);
                        }
                    }
                }
            }
        }
        report
    }

    /// Number of registered units.
    #[must_use]
    pub fn len(&self) -> usize {
        self.units.len()
    }

    /// True if no units are registered.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.units.is_empty()
    }
}

/// Spawns a unit's program.
fn spawn(spec: &UnitSpec) -> Result<Child> {
    if !spec.program.is_absolute() {
        return Err(AetherError::invalid(format!(
            "unit '{}' program must be an absolute path, got {:?}",
            spec.name, spec.program
        )));
    }
    match spec.program.metadata() {
        Ok(md) if md.is_file() => {}
        Ok(_) => {
            return Err(AetherError::invalid(format!(
                "unit '{}' program is not a regular file: {:?}",
                spec.name, spec.program
            )))
        }
        Err(e) => {
            return Err(AetherError::not_found(format!(
                "unit '{}' program missing: {:?} ({e})",
                spec.name, spec.program
            )))
        }
    }

    Command::new(&spec.program)
        .args(&spec.args)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| AetherError::io(format!("spawn {:?}: {e}", spec.program)))
}

/// Convenience: does `path` exist?
#[must_use]
pub fn exists(path: &Path) -> bool {
    path.exists()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_stat_handles_parens_in_comm() {
        // comm may contain spaces and parentheses; must split at the LAST ')'
        let raw = "1234 (weird ) name) S 111 222 333";
        let (ppid, state, name) = parse_stat(1234, raw).expect("parse");
        assert_eq!(name, "weird ) name");
        assert_eq!(state, 'S');
        assert_eq!(ppid, 111);
    }

    #[test]
    fn list_processes_returns_self() {
        let me = std::process::id();
        let procs = list_processes(10_000);
        assert!(!procs.is_empty(), "should at least see ourselves");
        assert!(procs.iter().any(|p| p.pid == me), "our own pid should be listed");
    }

    #[test]
    fn process_lookup_works() {
        let me = std::process::id();
        let p = process(me).expect("find self");
        assert_eq!(p.pid, me);
    }

    fn name(s: &str) -> ServiceName {
        ServiceName::new(s).unwrap()
    }

    #[test]
    fn start_stop_true_unit() {
        let mut sup = Supervisor::new(4, 50);
        sup.register(UnitSpec::new(name("true-unit"), "/bin/true")).unwrap();
        assert!(sup.start(&name("true-unit")).is_ok());

        // Let it exit, then a tick should observe the clean exit.
        std::thread::sleep(StdDuration::from_millis(200));
        let rep = sup.tick();
        assert!(rep.changed.contains(&name("true-unit")));
        let st = sup.status(&name("true-unit")).unwrap();
        // /bin/true exits 0, so it becomes Stopped (not Failed).
        assert_eq!(st.state, ServiceState::Stopped);
    }

    #[test]
    fn failing_unit_is_restarted_with_backoff_then_gives_up() {
        let mut sup = Supervisor::new(4, 50);
        let mut spec = UnitSpec::new(name("fail-unit"), "/bin/false");
        spec.max_restarts = 2;
        sup.register(spec).unwrap();
        sup.start(&name("fail-unit")).unwrap();

        // Drive several ticks; each exit schedules a backed-off restart.
        for _ in 0..60 {
            std::thread::sleep(StdDuration::from_millis(60));
            sup.tick();
            let st = sup.status(&name("fail-unit")).unwrap();
            if st.state == ServiceState::Failed {
                break;
            }
        }
        let st = sup.status(&name("fail-unit")).unwrap();
        assert_eq!(st.state, ServiceState::Failed, "must stop after max_restarts");
        assert!(st.restarts <= 3, "restarts must be bounded, got {}", st.restarts);
    }

    #[test]
    fn one_failing_unit_does_not_affect_others() {
        let mut sup = Supervisor::new(4, 50);
        sup.register(UnitSpec::new(name("bad"), "/bin/false")).unwrap();
        sup.register(UnitSpec::new(name("good"), "/bin/sleep").arg("30")).unwrap();
        sup.start(&name("bad")).unwrap();
        sup.start(&name("good")).unwrap();

        for _ in 0..10 {
            std::thread::sleep(StdDuration::from_millis(50));
            sup.tick();
        }
        // The good unit must still be running.
        let good = sup.status(&name("good")).unwrap();
        assert_eq!(good.state, ServiceState::Running, "healthy unit must survive a failing neighbour");
        let _ = sup.stop(&name("good"));
    }

    #[test]
    fn rejects_relative_program_path() {
        let mut sup = Supervisor::new(4, 50);
        sup.register(UnitSpec::new(name("rel"), "bin/true")).unwrap();
        assert!(sup.start(&name("rel")).is_err());
    }

    #[test]
    fn rejects_missing_program() {
        let mut sup = Supervisor::new(4, 50);
        sup.register(UnitSpec::new(name("missing"), "/nonexistent/program")).unwrap();
        let e = sup.start(&name("missing")).unwrap_err();
        assert_eq!(e.kind(), aether_common::ErrorKind::NotFound);
    }

    #[test]
    fn duplicate_registration_rejected() {
        let mut sup = Supervisor::new(4, 50);
        sup.register(UnitSpec::new(name("dup"), "/bin/true")).unwrap();
        assert!(sup.register(UnitSpec::new(name("dup"), "/bin/true")).is_err());
    }

    #[test]
    fn unknown_unit_operations_error() {
        let mut sup = Supervisor::new(4, 50);
        assert!(sup.start(&name("nope")).is_err());
        assert!(sup.stop(&name("nope")).is_err());
        assert!(sup.restart(&name("nope")).is_err());
        assert!(sup.status(&name("nope")).is_none());
    }

    #[test]
    fn start_is_idempotent() {
        let mut sup = Supervisor::new(4, 50);
        sup.register(UnitSpec::new(name("sleeper"), "/bin/sleep").arg("30")).unwrap();
        assert!(sup.start(&name("sleeper")).is_ok());
        assert!(sup.start(&name("sleeper")).is_ok(), "second start must be a no-op");
        let _ = sup.stop(&name("sleeper"));
    }
}
