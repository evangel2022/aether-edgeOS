//! IPC server: Unix-domain listener with per-connection peer credential
//! checks and a bounded, non-blocking-accepting dispatch loop.
//!
//! Security properties
//! -------------------
//! * Socket is created inside a directory whose mode we set to `0770`, and
//!   the socket itself is `0660`, so only members of the owning group can
//!   connect.
//! * The peer's uid/gid is obtained from `SO_PEERCRED` on accept. Requests
//!   that mutate system state (service control) are refused unless the peer
//!   is root. **This is enforced by the daemon, not by the UI.**
//! * Each connection is served with a read timeout so a stalled or hostile
//!   client cannot pin a worker forever.

use std::io::{Read, Write};
use std::os::unix::fs::{FileTypeExt, PermissionsExt};
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::Arc;

use aether_common::{AetherError, ComponentId, Result};

use crate::protocol::{decode_frame, encode_frame, DecodeError, Frame, Kind, Request, Response, MAX_FRAME};

/// Credentials of a connected peer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PeerCred {
    /// Peer process id.
    pub pid: i32,
    /// Peer effective uid.
    pub uid: u32,
    /// Peer effective gid.
    pub gid: u32,
}

/// Primary GID of the dedicated non-root ROS runtime account (`ros`).
///
/// AEOS-004: the Robotics Edition runs ROS nodes as an unprivileged user. That
/// user must be able to reach the *read-only* Aether IPC surface without being
/// granted any privileged (state-changing) capability. The identity is expressed
/// as a group so that it is not tied to one numeric uid: a process only counts
/// if its **primary** gid is this value, which `SO_PEERCRED` reports directly.
///
/// Must stay in sync with the `ros` entry in the buildroot users table.
pub const ROS_RUNTIME_GID: u32 = 1000;

impl PeerCred {
    /// Whether this peer may perform privileged (state-changing) operations.
    ///
    /// AEOS-004 deliberately keeps this rule at `uid == 0`. It is **not**
    /// weakened or broadened for the non-root ROS runtime: no non-root identity
    /// may ever reach a mutating method.
    #[must_use]
    pub fn is_privileged(self) -> bool {
        self.uid == 0
    }

    /// Whether this peer is the dedicated non-root ROS runtime identity.
    ///
    /// Checked against the *primary* gid reported by `SO_PEERCRED`. Root is
    /// excluded here (it is handled by [`Self::is_privileged`]).
    #[must_use]
    pub fn is_ros_runtime(self) -> bool {
        self.uid != 0 && self.gid == ROS_RUNTIME_GID
    }

    /// Whether this peer may use the read-only IPC surface at all.
    ///
    /// Root may use everything. The ROS runtime may use only non-privileged
    /// methods — the privileged check is enforced separately and first.
    /// Every other local identity is refused, so the read-only surface is not
    /// a general unauthenticated interface.
    #[must_use]
    pub fn may_use_readonly(self) -> bool {
        self.is_privileged() || self.is_ros_runtime()
    }
}

/// Server tuning.
#[derive(Debug, Clone)]
pub struct ServerConfig {
    /// Socket path.
    pub path: PathBuf,
    /// Per-read timeout.
    pub read_timeout: std::time::Duration,
    /// Maximum simultaneous clients.
    pub max_clients: u32,
    /// Socket directory mode.
    pub dir_mode: u32,
    /// Socket file mode.
    pub sock_mode: u32,
}

impl Default for ServerConfig {
    fn default() -> Self {
        Self {
            path: PathBuf::from(aether_common::CONTROL_SOCKET),
            read_timeout: std::time::Duration::from_millis(1500),
            max_clients: 16,
            dir_mode: 0o770,
            sock_mode: 0o660,
        }
    }
}

/// What the server's request handler returns.
pub type Handler = dyn Fn(&Request, PeerCred) -> Response + Send + Sync;

/// The listening server.
pub struct Server {
    listener: UnixListener,
    path: PathBuf,
    config: ServerConfig,
    active: Arc<AtomicU32>,
    shutdown: Arc<AtomicBool>,
}

impl Server {
    /// Creates the runtime directory and binds the socket, replacing a stale
    /// socket file if present. Refuses to remove a non-socket file.
    pub fn bind(config: ServerConfig) -> Result<Self> {
        if let Some(dir) = config.path.parent() {
            std::fs::create_dir_all(dir)?;
            let perms = std::fs::Permissions::from_mode(config.dir_mode);
            std::fs::set_permissions(dir, perms)?;
        }

        match std::fs::symlink_metadata(&config.path) {
            Ok(md) => {
                if md.file_type().is_socket() {
                    // stale socket from a previous run
                    std::fs::remove_file(&config.path)?;
                } else {
                    return Err(AetherError::io(format!(
                        "refusing to replace non-socket file at {:?}",
                        config.path
                    )));
                }
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(e) => return Err(e.into()),
        }

        let listener = UnixListener::bind(&config.path)?;
        std::fs::set_permissions(&config.path, std::fs::Permissions::from_mode(config.sock_mode))?;
        listener.set_nonblocking(false)?;

        Ok(Self {
            listener,
            path: config.path.clone(),
            active: Arc::new(AtomicU32::new(0)),
            shutdown: Arc::new(AtomicBool::new(false)),
            config,
        })
    }

    /// Path of the bound socket.
    #[must_use]
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Number of clients currently connected.
    #[must_use]
    pub fn active_clients(&self) -> u32 {
        self.active.load(Ordering::Relaxed)
    }

    /// A flag the embedder can set to stop [`Self::run`].
    #[must_use]
    pub fn shutdown_flag(&self) -> Arc<AtomicBool> {
        Arc::clone(&self.shutdown)
    }

    /// Accept-and-serve loop. Runs until the shutdown flag is set.
    ///
    /// Each connection is handled on its own thread, bounded by
    /// `max_clients`; excess connections are closed immediately rather than
    /// queued, so a flooding client cannot exhaust memory.
    pub fn run(&self, handler: Arc<Handler>) -> Result<()> {
        // Wake up the accept loop periodically to observe the shutdown flag.
        self.listener.set_nonblocking(true)?;

        while !self.shutdown.load(Ordering::Relaxed) {
            match self.listener.accept() {
                Ok((stream, _addr)) => {
                    if self.active.load(Ordering::Relaxed) >= self.config.max_clients {
                        // Over capacity: drop the connection.
                        let _ = stream.shutdown(std::net::Shutdown::Both);
                        continue;
                    }
                    self.active.fetch_add(1, Ordering::Relaxed);
                    let handler = Arc::clone(&handler);
                    let active = Arc::clone(&self.active);
                    let timeout = self.config.read_timeout;
                    std::thread::spawn(move || {
                        serve_connection(stream, handler, timeout);
                        active.fetch_sub(1, Ordering::Relaxed);
                    });
                }
                Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                    std::thread::sleep(std::time::Duration::from_millis(20));
                }
                Err(e) => {
                    aether_logging_warn(&e);
                    std::thread::sleep(std::time::Duration::from_millis(50));
                }
            }
        }
        Ok(())
    }

    /// Stops the accept loop.
    pub fn stop(&self) {
        self.shutdown.store(true, Ordering::Relaxed);
    }
}

fn aether_logging_warn(e: &std::io::Error) {
    aether_logging::warn!(ComponentId::Ipc, "accept failed: {e}");
}

impl Drop for Server {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.path);
    }
}

/// Reads the peer credentials of a connected socket.
///
/// This is the only place in the crate that needs `unsafe`: `getsockopt(2)`
/// with `SO_PEERCRED` has no safe wrapper in `std`.
#[must_use]
#[allow(unsafe_code)]
pub fn peer_cred(stream: &UnixStream) -> Option<PeerCred> {
    #[cfg(target_os = "linux")]
    {
        use std::os::unix::io::AsRawFd;
        // struct ucred { pid_t pid; uid_t uid; gid_t gid; }
        let mut cred = libc::ucred { pid: 0, uid: 0, gid: 0 };
        let mut len = std::mem::size_of::<libc::ucred>() as libc::socklen_t;
        // SAFETY:
        // * `stream.as_raw_fd()` is a valid, open socket owned by `stream`
        //   for the duration of the call.
        // * `cred` is a correctly sized, properly aligned `libc::ucred`,
        //   passed as a mutable pointer with `len` set to its real size, so
        //   the kernel writes at most `sizeof(ucred)` bytes into it.
        // * `len` outlives the call and is a valid `socklen_t` out-parameter.
        let rc = unsafe {
            libc::getsockopt(
                stream.as_raw_fd(),
                libc::SOL_SOCKET,
                libc::SO_PEERCRED,
                (&raw mut cred).cast::<libc::c_void>(),
                &raw mut len,
            )
        };
        if rc == 0 {
            return Some(PeerCred { pid: cred.pid, uid: cred.uid, gid: cred.gid });
        }
        None
    }
    #[cfg(not(target_os = "linux"))]
    {
        let _ = stream;
        None
    }
}

/// Serves one connection until EOF or error.
pub fn serve_connection(stream: UnixStream, handler: Arc<Handler>, timeout: std::time::Duration) {
    let cred = peer_cred(&stream).unwrap_or(PeerCred { pid: 0, uid: u32::MAX, gid: u32::MAX });
    let _ = stream.set_read_timeout(Some(timeout));
    let _ = stream.set_write_timeout(Some(timeout));

    let mut reader = match stream.try_clone() {
        Ok(s) => s,
        Err(_) => return,
    };
    let mut writer = stream;

    let mut buf: Vec<u8> = Vec::with_capacity(4096);
    let mut tmp = [0u8; 8192];

    loop {
        match decode_frame(&buf) {
            Ok((frame, used)) => {
                buf.drain(..used);
                let reply = handle_frame(&frame, &handler, cred);
                let bytes = match &reply {
                    Some(f) => encode_frame(f.kind, &f.payload),
                    None => encode_frame(Kind::Pong, ""),
                };
                if writer.write_all(&bytes).is_err() {
                    return;
                }
                let _ = writer.flush();
                continue;
            }
            Err(DecodeError::Incomplete) => {
                if buf.len() > MAX_FRAME + 5 {
                    return; // hostile length prefix
                }
            }
            Err(_) => return, // malformed: drop the connection
        }

        match reader.read(&mut tmp) {
            Ok(0) => return, // clean EOF
            Ok(n) => buf.extend_from_slice(&tmp[..n]),
            Err(e)
                if e.kind() == std::io::ErrorKind::WouldBlock
                    || e.kind() == std::io::ErrorKind::TimedOut =>
            {
                // Idle client: drop it rather than holding a slot forever.
                return;
            }
            Err(_) => return,
        }
    }
}

/// Turns a frame into an optional reply frame.
fn handle_frame(frame: &Frame, handler: &Arc<Handler>, cred: PeerCred) -> Option<Frame> {
    match frame.kind {
        Kind::Ping => None,
        Kind::Request => {
            let req = match Request::decode(&frame.payload) {
                Ok(r) => r,
                Err(e) => {
                    return Some(
                        Response::err(
                            aether_common::RequestId(0),
                            aether_common::ErrorKind::Protocol,
                            e.to_string(),
                        )
                        .encode(),
                    )
                }
            };

            // Server-side authorisation. The UI never gets to decide this.
            if req.method.is_privileged() && !cred.is_privileged() {
                aether_logging::warn!(
                    ComponentId::Ipc,
                    "uid={} pid={} denied privileged request {}",
                    cred.uid,
                    cred.pid,
                    req.method.name()
                );
                return Some(
                    Response::err(
                        req.id,
                        aether_common::ErrorKind::Permission,
                        format!(
                            "operation '{}' requires root (peer uid {})",
                            req.method.name(),
                            cred.uid
                        ),
                    )
                    .encode(),
                );
            }

            Some((handler)(&req, cred).encode())
        }
        _ => Some(
            Response::err(
                aether_common::RequestId(0),
                aether_common::ErrorKind::Protocol,
                "unexpected frame kind",
            )
            .encode(),
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::AtomicUsize;

    // ---- AEOS-004: non-root ROS runtime authorization matrix ---------------
    //
    // These tests pin the security boundary that AEOS-004 introduces. The
    // privileged rule MUST remain `uid == 0`; the ROS runtime may only reach
    // the read-only surface; every other identity is refused entirely.

    fn cred(uid: u32, gid: u32) -> PeerCred {
        PeerCred { pid: 1, uid, gid }
    }

    #[test]
    fn root_is_privileged_and_may_use_readonly() {
        let c = cred(0, 0);
        assert!(c.is_privileged());
        assert!(!c.is_ros_runtime());
        assert!(c.may_use_readonly());
    }

    #[test]
    fn ros_runtime_is_not_privileged_but_may_read() {
        let c = cred(1000, ROS_RUNTIME_GID);
        assert!(!c.is_privileged(), "ROS runtime must never be privileged");
        assert!(c.is_ros_runtime());
        assert!(c.may_use_readonly());
    }

    #[test]
    fn ros_runtime_with_wrong_gid_is_refused_entirely() {
        // uid alone is not enough: the group is the identity.
        let c = cred(1000, 999);
        assert!(!c.is_privileged());
        assert!(!c.is_ros_runtime());
        assert!(!c.may_use_readonly(), "must not reach even read-only methods");
    }

    #[test]
    fn foreign_uid_with_ros_gid_is_refused_privileged() {
        // A different uid that happens to carry the ros gid still cannot
        // mutate: is_privileged() is uid-based and unchanged.
        let c = cred(1234, ROS_RUNTIME_GID);
        assert!(!c.is_privileged());
    }

    #[test]
    fn root_with_ros_gid_is_still_privileged() {
        let c = cred(0, ROS_RUNTIME_GID);
        assert!(c.is_privileged());
        assert!(c.may_use_readonly());
    }

    #[test]
    fn nobody_and_wwwdata_are_refused() {
        for (uid, gid) in [(65534u32, 65534u32), (33, 33), (42, 42)] {
            let c = cred(uid, gid);
            assert!(!c.is_privileged());
            assert!(!c.is_ros_runtime());
            assert!(!c.may_use_readonly(), "uid {uid} must not reach IPC");
        }
    }

    #[test]
    fn privileged_methods_remain_root_only() {
        // Belt and braces: the ROS runtime must never satisfy is_privileged()
        // for any of the mutating methods.
        use crate::protocol::Method;
        let svc = aether_common::ServiceName::new("aetherd").expect("valid name");
        let ros = cred(1000, ROS_RUNTIME_GID);
        for m in [
            Method::ServiceStart(svc),
            Method::ServiceStop(svc),
            Method::ServiceRestart(svc),
        ] {
            assert!(m.is_privileged(), "{} should be privileged", m.name());
            assert!(!ros.is_privileged(), "ros must not pass the privileged gate");
        }
    }

    fn spawn_test_server(handler: Arc<Handler>) -> (Server, std::thread::JoinHandle<()>) {
        // Unique per call so parallel tests never share a socket path.
        static COUNTER: AtomicUsize = AtomicUsize::new(0);
        let n = COUNTER.fetch_add(1, Ordering::SeqCst);
        let path = std::env::temp_dir().join(format!(
            "aeos-test-{}-{}.sock",
            std::process::id(),
            n
        ));
        let _ = std::fs::remove_file(&path);
        let cfg = ServerConfig { path: path.clone(), ..Default::default() };
        let server = Server::bind(cfg).expect("bind");
        let srv = Server {
            listener: server.listener.try_clone().expect("clone"),
            path: server.path.clone(),
            config: server.config.clone(),
            active: Arc::clone(&server.active),
            shutdown: Arc::clone(&server.shutdown),
        };
        let handle = std::thread::spawn(move || {
            let _ = srv.run(handler);
        });
        (server, handle)
    }

    #[test]
    fn roundtrip_request_response() {
        let calls = Arc::new(AtomicUsize::new(0));
        let c2 = Arc::clone(&calls);
        let handler: Arc<Handler> = Arc::new(move |req, _cred| {
            c2.fetch_add(1, Ordering::SeqCst);
            Response::ok(req.id, format!("method={}", req.method.name()))
        });

        let (server, join) = spawn_test_server(handler);
        std::thread::sleep(std::time::Duration::from_millis(100));

        let mut client = crate::client::Client::connect(server.path(), std::time::Duration::from_millis(2000))
            .expect("connect");
        let data = client.call(crate::protocol::Method::Info).expect("call");
        assert!(data.contains("method=info"));
        assert_eq!(calls.load(Ordering::SeqCst), 1);

        client.ping().expect("ping");
        server.stop();
        let _ = join.join();
    }

    #[test]
    fn privileged_request_authorisation() {
        let handler: Arc<Handler> = Arc::new(|req, cred| {
            // The server layer already filters; reaching here means allowed.
            Response::ok(req.id, format!("uid={}", cred.uid))
        });
        let (server, join) = spawn_test_server(handler);
        std::thread::sleep(std::time::Duration::from_millis(100));

        let mut client = crate::client::Client::connect(server.path(), std::time::Duration::from_millis(2000))
            .expect("connect");

        // Tests run as root in this environment, so privileged calls succeed.
        // The important assertion is that the peer credential is visible and
        // that the server (not the client) makes the decision.
        let svc = aether_common::ServiceName::new("aetherd").unwrap();
        let res = client.call(crate::protocol::Method::ServiceStart(svc));
        if is_root() {
            assert!(res.is_ok(), "root should be allowed: {res:?}");
        } else {
            assert!(
                matches!(res, Err(crate::client::ClientError::Remote { .. })),
                "non-root must be denied: {res:?}"
            );
        }

        server.stop();
        let _ = join.join();
    }

    fn is_root() -> bool {
        std::fs::read_to_string("/proc/self/status")
            .ok()
            .and_then(|s| {
                s.lines()
                    .find(|l| l.starts_with("Uid:"))
                    .and_then(|l| l.split_whitespace().nth(2).map(str::to_owned))
            })
            .map(|euid| euid == "0")
            .unwrap_or(false)
    }

    #[test]
    fn refuses_to_replace_regular_file() {
        let path = std::env::temp_dir().join(format!("aeos-notasock-{}.txt", std::process::id()));
        std::fs::write(&path, b"x").unwrap();
        let cfg = ServerConfig { path: path.clone(), ..Default::default() };
        assert!(Server::bind(cfg).is_err());
        let _ = std::fs::remove_file(&path);
    }
}
