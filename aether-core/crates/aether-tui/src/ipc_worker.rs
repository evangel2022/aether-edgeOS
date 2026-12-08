//! IPC worker thread.
//!
//! All socket traffic happens off the UI thread. The worker owns the client
//! connection, reconnects transparently if the daemon restarts, and returns
//! results over a channel. A hung daemon therefore degrades the UI to "stale
//! data + timeout message" instead of freezing it.

use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender};
use std::time::{Duration, Instant};

use aether_common::{AetherError, ComponentId};
use aether_ipc::{Client, ClientError, Method};

use crate::app::{Action, DataKey, ServiceOp};

/// Message from the worker to the UI.
#[derive(Debug, Clone)]
pub enum Reply {
    /// A data payload for `key`.
    Data {
        /// Which cached dataset this payload belongs to.
        key: DataKey,
        /// The daemon's rendered response.
        payload: String,
    },
    /// A service action completed.
    ActionDone(String),
    /// A failure, already humanised.
    Failed(String),
    /// Connection state changed.
    Connected(bool),
}

/// Request sent from the UI thread to the worker.
#[derive(Debug, Clone)]
pub struct Job {
    /// What to do.
    pub action: Action,
}

/// Worker configuration.
#[derive(Debug, Clone)]
pub struct WorkerConfig {
    /// Socket path.
    pub socket: std::path::PathBuf,
    /// Per-request timeout.
    pub timeout: Duration,
}

impl Default for WorkerConfig {
    fn default() -> Self {
        Self {
            socket: std::path::PathBuf::from(aether_common::CONTROL_SOCKET),
            timeout: Duration::from_millis(1500),
        }
    }
}

/// Starts the worker thread, returning the job sender and reply receiver.
pub fn spawn(cfg: WorkerConfig) -> (Sender<Job>, Receiver<Reply>) {
    let (job_tx, job_rx) = std::sync::mpsc::channel::<Job>();
    let (reply_tx, reply_rx) = std::sync::mpsc::channel::<Reply>();

    std::thread::Builder::new()
        .name("aether-ipc".into())
        .spawn(move || run(cfg, job_rx, reply_tx))
        .expect("spawn ipc worker");

    (job_tx, reply_rx)
}

fn run(cfg: WorkerConfig, jobs: Receiver<Job>, replies: Sender<Reply>) {
    let mut client: Option<Client> = None;
    let mut announced_down = false;

    loop {
        // Block until the first job arrives (no polling when idle).
        let Ok(job) = jobs.recv() else { return };

        // Handle quit immediately.
        if matches!(job.action, Action::Quit) {
            return;
        }

        // Establish/re-establish the connection lazily.
        if client.is_none() {
            match Client::connect(&cfg.socket, cfg.timeout) {
                Ok(c) => {
                    client = Some(c);
                    if announced_down || !announced_down {
                        let _ = replies.send(Reply::Connected(true));
                    }
                    announced_down = false;
                }
                Err(e) => {
                    announced_down = true;
                    let _ = replies.send(Reply::Connected(false));
                    let _ = replies.send(Reply::Failed(humanise(&e)));
                    continue;
                }
            }
        }

        let Some(c) = client.as_mut() else { continue };
        let started = Instant::now();
        let outcome: Result<String, ClientError> = match &job.action {
            Action::Fetch { method, .. } => c.call(method.clone()),
            Action::ServiceOp { op, name } => {
                let m = match op {
                    ServiceOp::Start => Method::ServiceStart(*name),
                    ServiceOp::Stop => Method::ServiceStop(*name),
                    ServiceOp::Restart => Method::ServiceRestart(*name),
                };
                c.call(m)
            }
            Action::Quit => return,
        };
        let elapsed_ms = started.elapsed().as_secs_f64() * 1000.0;

        match outcome {
            Ok(payload) => {
                match &job.action {
                    Action::Fetch { target, .. } => {
                        aether_logging::debug!(
                            ComponentId::Tui,
                            "ipc {target:?} ok in {elapsed_ms:.1}ms"
                        );
                        let _ = replies.send(Reply::Data { key: *target, payload });
                    }
                    Action::ServiceOp { .. } => {
                        let _ = replies.send(Reply::Connected(true));
                        let _ = replies.send(Reply::ActionDone(payload));
                    }
                    Action::Quit => return,
                }
            }
            Err(e) => {
                // Transport failures drop the connection so the next job
                // reconnects rather than reusing a dead socket.
                let reestablish = matches!(
                    e,
                    ClientError::NotRunning | ClientError::Transport(_) | ClientError::Timeout
                );
                if reestablish {
                    client = None;
                }
                let msg = humanise(&e);
                aether_logging::warn!(ComponentId::Tui, "ipc request failed: {msg}");
                let _ = replies.send(Reply::Failed(msg));
            }
        }
    }
}

/// Turns a client error into a short, user-facing sentence.
#[must_use]
pub fn humanise(e: &ClientError) -> String {
    match e {
        ClientError::NotRunning => "aetherd is not running".to_string(),
        ClientError::Timeout => "request timed out".to_string(),
        ClientError::Remote { kind, message } => {
            format!("{}: {message}", kind.as_str())
        }
        ClientError::Transport(m) => format!("connection problem: {m}"),
    }
}

/// Convenience for mapping an `AetherError` to a UI message.
#[must_use]
pub fn humanise_aether(e: &AetherError) -> String {
    e.message().to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn humanise_covers_all_variants() {
        assert_eq!(humanise(&ClientError::NotRunning), "aetherd is not running");
        assert_eq!(humanise(&ClientError::Timeout), "request timed out");
        assert!(humanise(&ClientError::Remote {
            kind: aether_common::ErrorKind::Permission,
            message: "denied".into()
        })
        .contains("denied"));
        assert!(humanise(&ClientError::Transport("boom".into())).contains("boom"));
    }

    #[test]
    fn worker_reports_daemon_absent_without_hanging() {
        let cfg = WorkerConfig {
            socket: std::path::PathBuf::from("/run/aether/definitely-absent.sock"),
            timeout: Duration::from_millis(200),
        };
        let (tx, rx) = spawn(cfg);
        tx.send(Job { action: Action::Fetch { target: DataKey::Info, method: Method::Info } })
            .unwrap();
        // Must answer quickly with a failure, never block the UI.
        let first = rx.recv_timeout(Duration::from_secs(5)).expect("worker must reply");
        assert!(matches!(first, Reply::Connected(false) | Reply::Failed(_)));
        drop(tx); // closing the sender ends the worker
    }

    #[test]
    fn quit_job_stops_worker() {
        let cfg = WorkerConfig::default();
        let (tx, rx) = spawn(cfg);
        tx.send(Job { action: Action::Quit }).unwrap();
        drop(tx);
        // Worker exits; receiver reports disconnect.
        assert!(rx.recv_timeout(Duration::from_secs(2)).is_err());
    }
}

/// Re-export for callers that prefer a single import.
pub use std::sync::mpsc::channel as make_channel;

impl Reply {
    /// True when this reply should trigger a redraw.
    #[must_use]
    pub fn warrants_redraw(&self) -> bool {
        match self {
            Self::Data { .. } | Self::ActionDone(_) | Self::Failed(_) | Self::Connected(_) => true,
        }
    }
}

impl Job {
    /// Builds a fetch job.
    #[must_use]
    pub fn fetch(target: DataKey, method: Method) -> Self {
        Self { action: Action::Fetch { target, method } }
    }
}

#[allow(dead_code)]
fn _unused(_: RecvTimeoutError) {}
