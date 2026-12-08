//! Daemon core: shared state, subsystem owners and the main loop.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration as StdDuration;

use aether_common::{AetherError, ComponentId, Duration, Result, ServiceName, CONTROL_SOCKET};
use aether_config::Config;
use aether_ipc::{PeerCred, Request, Response, Server, ServerConfig};
use aether_monitor::Monitor;
use aether_runtime::{ServiceStatus, Supervisor, UnitSpec};

use crate::handlers::handle;
use crate::render;

/// Shared, thread-safe daemon state.
pub struct State {
    /// Effective configuration.
    pub config: Config,
    /// Monitor (guarded: sampled by the loop, read by request handlers).
    pub monitor: std::sync::Mutex<Monitor>,
    /// Last sample, cached so requests are cheap.
    pub last_sample: std::sync::Mutex<Option<aether_monitor::Sample>>,
    /// Service supervisor.
    pub supervisor: std::sync::Mutex<Supervisor>,
    /// When the daemon started.
    pub started_at: aether_common::Instant,
    /// Number of requests served (diagnostics).
    pub requests: std::sync::atomic::AtomicU64,
}

impl State {
    /// Snapshots the supervisor's unit statuses.
    pub fn service_statuses(&self) -> Vec<ServiceStatus> {
        self.supervisor
            .lock()
            .map(|s| s.statuses())
            .unwrap_or_default()
    }

    /// Starts / stops / restarts a unit.
    pub fn service_action(&self, action: ServiceAction, name: &ServiceName) -> Result<()> {
        let mut sup = self
            .supervisor
            .lock()
            .map_err(|_| AetherError::internal("supervisor lock poisoned"))?;
        match action {
            ServiceAction::Start => sup.start(name),
            ServiceAction::Stop => sup.stop(name),
            ServiceAction::Restart => sup.restart(name),
        }
    }
}

/// Which lifecycle action to apply to a unit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ServiceAction {
    /// Start the unit.
    Start,
    /// Stop the unit.
    Stop,
    /// Restart the unit.
    Restart,
}

/// The daemon.
pub struct Daemon {
    state: Arc<State>,
    server: Server,
    shutdown: Arc<AtomicBool>,
}

impl Daemon {
    /// Builds the daemon: binds the socket and registers the default units.
    pub fn new(config: Config) -> Result<Self> {
        let state = Arc::new(State {
            monitor: std::sync::Mutex::new(Monitor::new(
                config.monitor.history_len,
                Duration::from_millis(config.monitor.interval_ms),
            )),
            last_sample: std::sync::Mutex::new(None),
            supervisor: std::sync::Mutex::new(Supervisor::new(
                config.runtime.max_services,
                config.runtime.restart_backoff_ms,
            )),
            started_at: aether_common::Instant::now(),
            requests: std::sync::atomic::AtomicU64::new(0),
            config: config.clone(),
        });

        register_default_units(&state)?;

        let server_cfg = ServerConfig {
            path: config.ipc.socket_path.clone(),
            read_timeout: StdDuration::from_millis(config.ipc.request_timeout_ms.min(1500)),
            max_clients: config.ipc.max_clients as u32,
            ..Default::default()
        };

        let server = Server::bind(server_cfg)?;
        aether_logging::info!(ComponentId::Ipc, "listening on {}", server.path().display());

        Ok(Self { state, server, shutdown: Arc::new(AtomicBool::new(false)) })
    }

    /// Access to shared state (used by tests).
    #[must_use]
    pub fn state(&self) -> Arc<State> {
        Arc::clone(&self.state)
    }

    /// Runs the daemon until signalled.
    ///
    /// Three cooperating threads:
    /// * the main thread runs the supervision + sampling loop,
    /// * one thread owns the IPC accept loop,
    /// * a small thread watches for termination signals.
    ///
    /// If the IPC server dies, the supervision loop keeps the system's core
    /// services alive; if supervision panics, the IPC loop is unaffected.
    pub fn run(self) -> Result<()> {
        install_signal_handlers();
        let want_running = Arc::clone(&self.shutdown);

        // Shutdown watcher: turns a caught signal into the shutdown flag.
        {
            let flag = Arc::clone(&want_running);
            std::thread::spawn(move || {
                while !flag.load(Ordering::Relaxed) {
                    if signal_received() {
                        aether_logging::info!(ComponentId::Daemon, "signal received, shutting down");
                        flag.store(true, Ordering::Relaxed);
                        break;
                    }
                    std::thread::sleep(StdDuration::from_millis(100));
                }
            });
        }

        // IPC server thread.
        let state_for_ipc = Arc::clone(&self.state);
        let shutdown_flag = self.server.shutdown_flag();
        let server_handle = {
            let handler: Arc<aether_ipc::server::Handler> = Arc::new(move |req, cred| {
                state_for_ipc.requests.fetch_add(1, Ordering::Relaxed);
                serve_request(&state_for_ipc, req, cred)
            });
            std::thread::spawn(move || {
                if let Err(e) = self.server.run(handler) {
                    aether_logging::error!(ComponentId::Ipc, "server stopped: {}", e.full_message());
                }
            })
        };

        // ---- main supervision + sampling loop ----
        let monitor_interval = self.state.config.monitor.interval_ms;
        while !want_running.load(Ordering::Relaxed) {
            // Sample only when due: this is the single place that decides the
            // monitoring rate, so the loop can never become a busy poller.
            if let Ok(mut mon) = self.state.monitor.lock() {
                if let Some(s) = mon.maybe_sample() {
                    if let Ok(mut last) = self.state.last_sample.lock() {
                        *last = Some(s);
                    }
                }
            }
            // Supervise services.
            if let Ok(mut sup) = self.state.supervisor.lock() {
                let rep = sup.tick();
                for n in rep.changed {
                    aether_logging::debug!(ComponentId::Runtime, "unit {} changed state", n);
                }
            }
            // Sleep in small slices so signals stay responsive, but far larger
            // than the sampling period is wrong; slice = min(interval, 100ms).
            std::thread::sleep(StdDuration::from_millis(monitor_interval.min(100).max(20)));
        }

        aether_logging::info!(ComponentId::Daemon, "shutting down");
        shutdown_flag.store(true, Ordering::Relaxed);

        // Stop everything we started.
        if let Ok(mut sup) = self.state.supervisor.lock() {
            for st in sup.statuses() {
                if st.state == aether_runtime::ServiceState::Running {
                    let _ = sup.stop(&st.name);
                }
            }
        }
        let _ = server_handle.join();
        aether_logging::info!(ComponentId::Daemon, "stopped");
        Ok(())
    }
}

/// Registers the built-in units. Missing binaries are logged and skipped
/// rather than failing the daemon, so a trimmed image still boots.
fn register_default_units(state: &State) -> Result<()> {
    let mut sup = state
        .supervisor
        .lock()
        .map_err(|_| AetherError::internal("supervisor lock poisoned"))?;

    // A tiny watchdog unit used to demonstrate supervision and to give the
    // Service Manager page something real to show. It is a real service:
    // it sleeps in a loop, so its state, pid and restarts are genuine.
    let name = ServiceName::new("aether-heartbeat")?;
    match sup.register(UnitSpec::new(name, "/bin/sh").arg("-c").arg("exec sleep 2147483647")) {
        Ok(()) => {
            if let Err(e) = sup.start(&name) {
                aether_logging::warn!(ComponentId::Runtime, "heartbeat unit did not start: {}", e.message());
            }
        }
        Err(e) => {
            aether_logging::warn!(ComponentId::Runtime, "heartbeat unit not registered: {}", e.message());
        }
    }
    Ok(())
}

/// Dispatches one request to the appropriate backend.
pub(crate) fn serve_request(state: &State, req: &Request, cred: PeerCred) -> Response {
    match handle(state, req, cred) {
        Ok(body) => Response::ok(req.id, body),
        Err(e) => {
            aether_logging::warn!(
                ComponentId::Ipc,
                "request {} from uid {} failed: {}",
                req.method.name(),
                cred.uid,
                e.message()
            );
            Response::err(req.id, e.kind(), e.message())
        }
    }
}

// ---------------------------------------------------------------------------
// Signal handling
// ---------------------------------------------------------------------------
//
// SIGINT/SIGTERM must request a clean shutdown. The only `unsafe` in this
// binary is the `signal(2)` registration below, which installs a handler that
// performs a single atomic store — async-signal-safe by construction.

/// Set to true by the SIGINT/SIGTERM handler.
static GOT_SIGNAL: AtomicBool = AtomicBool::new(false);

/// The only unsafe in aetherd: register async-signal-safe handlers.
#[allow(unsafe_code)]
fn install_signal_handlers() {
    // SAFETY: `on_signal` only performs an atomic store, which is
    // async-signal-safe. `signal(2)` is called with valid signal numbers and
    // a valid function pointer, during single-threaded startup.
    unsafe {
        let handler: extern "C" fn(libc::c_int) = on_signal;
        libc::signal(libc::SIGINT, handler as libc::sighandler_t);
        libc::signal(libc::SIGTERM, handler as libc::sighandler_t);
        // Writing to a closed socket / broken pipe must not kill the daemon.
        libc::signal(libc::SIGPIPE, libc::SIG_IGN);
    }
}

extern "C" fn on_signal(_sig: libc::c_int) {
    GOT_SIGNAL.store(true, Ordering::Relaxed);
}

/// True once SIGINT/SIGTERM has been received.
fn signal_received() -> bool {
    GOT_SIGNAL.load(Ordering::Relaxed)
}

/// Default socket path, re-exported for convenience in tests.
#[must_use]
pub fn default_socket() -> &'static str {
    CONTROL_SOCKET
}

// Keep render referenced even if an individual build trims features.
#[allow(dead_code)]
fn _touch() {
    let _ = render::service_table(&[]);
}

/// Builds a `State` for unit tests without touching the filesystem or sockets.
#[cfg(test)]
pub fn test_state() -> State {
    let cfg = Config::default();
    State {
        monitor: std::sync::Mutex::new(Monitor::new(
            cfg.monitor.history_len,
            Duration::from_millis(cfg.monitor.interval_ms),
        )),
        last_sample: std::sync::Mutex::new(None),
        supervisor: std::sync::Mutex::new(Supervisor::new(4, 100)),
        started_at: aether_common::Instant::now(),
        requests: std::sync::atomic::AtomicU64::new(0),
        config: cfg,
    }
}
