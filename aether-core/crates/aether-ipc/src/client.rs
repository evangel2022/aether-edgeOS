//! Blocking IPC client.
//!
//! Kept deliberately simple and synchronous: the TUI runs its IPC calls on a
//! dedicated worker thread and receives results over a channel, so a slow or
//! hung daemon can never block the UI thread or freeze rendering.

use std::io::{Read, Write};
use std::os::unix::net::UnixStream;
use std::path::{Path, PathBuf};
use std::time::Duration;

use aether_common::{AetherError, ErrorKind, RequestId, Result};

use crate::protocol::{
    decode_frame, encode_frame, Frame, Kind, Method, Request, Response, MAX_FRAME,
};

/// Client-side failure modes that the caller may want to distinguish.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ClientError {
    /// The daemon is not reachable (not started, or socket missing).
    NotRunning,
    /// The request timed out.
    Timeout,
    /// The daemon replied with an error.
    Remote {
        /// Error category from the daemon.
        kind: ErrorKind,
        /// Message from the daemon.
        message: String,
    },
    /// Transport or protocol problem.
    Transport(String),
}

impl std::fmt::Display for ClientError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NotRunning => f.write_str("aetherd is not running"),
            Self::Timeout => f.write_str("request timed out"),
            Self::Remote { kind, message } => write!(f, "{}: {message}", kind.as_str()),
            Self::Transport(m) => write!(f, "transport error: {m}"),
        }
    }
}

impl std::error::Error for ClientError {}

impl From<ClientError> for AetherError {
    fn from(e: ClientError) -> Self {
        match e {
            ClientError::NotRunning => AetherError::unavailable("aetherd is not running"),
            ClientError::Timeout => AetherError::timeout("request timed out"),
            ClientError::Remote { kind, message } => AetherError::new(kind, message),
            ClientError::Transport(m) => AetherError::io(m),
        }
    }
}

/// A connected IPC client.
pub struct Client {
    stream: UnixStream,
    next_id: u64,
    read_buf: Vec<u8>,
    path: PathBuf,
}

impl Client {
    /// Connects to the daemon at `path` with the given timeout.
    pub fn connect(path: &Path, timeout: Duration) -> std::result::Result<Self, ClientError> {
        let stream = UnixStream::connect(path).map_err(|e| match e.kind() {
            std::io::ErrorKind::NotFound | std::io::ErrorKind::ConnectionRefused => {
                ClientError::NotRunning
            }
            _ => ClientError::Transport(e.to_string()),
        })?;
        stream
            .set_read_timeout(Some(timeout))
            .map_err(|e| ClientError::Transport(e.to_string()))?;
        stream
            .set_write_timeout(Some(timeout))
            .map_err(|e| ClientError::Transport(e.to_string()))?;
        Ok(Self {
            stream,
            next_id: 1,
            read_buf: Vec::with_capacity(4096),
            path: path.to_path_buf(),
        })
    }

    /// Connects to the default control socket.
    pub fn connect_default(timeout: Duration) -> std::result::Result<Self, ClientError> {
        Self::connect(Path::new(aether_common::CONTROL_SOCKET), timeout)
    }

    /// The socket path in use.
    #[must_use]
    pub fn path(&self) -> &Path {
        &self.path
    }

    fn send_frame(&mut self, kind: Kind, payload: &str) -> std::result::Result<(), ClientError> {
        let bytes = encode_frame(kind, payload);
        self.stream
            .write_all(&bytes)
            .map_err(|e| match e.kind() {
                std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut => {
                    ClientError::Timeout
                }
                _ => ClientError::Transport(e.to_string()),
            })?;
        self.stream
            .flush()
            .map_err(|e| ClientError::Transport(e.to_string()))
    }

    fn read_frame(&mut self) -> std::result::Result<Frame, ClientError> {
        loop {
            match decode_frame(&self.read_buf) {
                Ok((frame, used)) => {
                    self.read_buf.drain(..used);
                    return Ok(frame);
                }
                Err(crate::protocol::DecodeError::Incomplete) => {
                    if self.read_buf.len() > MAX_FRAME + 5 {
                        return Err(ClientError::Transport("frame exceeds limit".into()));
                    }
                    let mut tmp = [0u8; 8192];
                    match self.stream.read(&mut tmp) {
                        Ok(0) => {
                            return Err(ClientError::Transport("daemon closed the connection".into()))
                        }
                        Ok(n) => self.read_buf.extend_from_slice(&tmp[..n]),
                        Err(e)
                            if e.kind() == std::io::ErrorKind::WouldBlock
                                || e.kind() == std::io::ErrorKind::TimedOut =>
                        {
                            return Err(ClientError::Timeout)
                        }
                        Err(e) => return Err(ClientError::Transport(e.to_string())),
                    }
                }
                Err(e) => return Err(ClientError::Transport(e.to_string())),
            }
        }
    }

    /// Performs a request/response exchange.
    pub fn call(&mut self, method: Method) -> std::result::Result<String, ClientError> {
        let id = RequestId(self.next_id);
        self.next_id = self.next_id.wrapping_add(1);

        let req = Request::new(id, method);
        self.send_frame(Kind::Request, &req.encode())?;

        // Events may arrive interleaved; skip them while waiting for our id.
        loop {
            let frame = self.read_frame()?;
            match frame.kind {
                Kind::Response | Kind::Error => {
                    let resp = Response::decode(&frame)
                        .map_err(|e| ClientError::Transport(e.to_string()))?;
                    if resp.id != id {
                        // Stale response for an earlier (abandoned) request.
                        continue;
                    }
                    return match resp.body {
                        crate::protocol::Body::Ok(d) => Ok(d),
                        crate::protocol::Body::Err { kind, message } => {
                            Err(ClientError::Remote { kind, message })
                        }
                    };
                }
                Kind::Event => continue,
                _ => continue,
            }
        }
    }

    /// Checks that the daemon answers a ping.
    pub fn ping(&mut self) -> std::result::Result<(), ClientError> {
        self.send_frame(Kind::Ping, "")?;
        let frame = self.read_frame()?;
        if frame.kind == Kind::Pong {
            Ok(())
        } else {
            Err(ClientError::Transport(format!("unexpected reply {:?}", frame.kind)))
        }
    }
}

impl std::fmt::Debug for Client {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Client").field("path", &self.path).finish()
    }
}

/// Maps an `AetherError` to the closest `ClientError` (used by daemon-side
/// helpers that convert internal errors before replying).
impl From<AetherError> for ClientError {
    fn from(e: AetherError) -> Self {
        ClientError::Remote { kind: e.kind(), message: e.message().to_owned() }
    }
}

/// Convenience: build a client, run `f`, map any error into `Result<_, ClientError>`.
pub fn with_client<T>(
    path: &Path,
    timeout: Duration,
    mut f: impl FnMut(&mut Client) -> std::result::Result<T, ClientError>,
) -> std::result::Result<T, ClientError> {
    let mut c = Client::connect(path, timeout)?;
    f(&mut c)
}

/// `Result` alias used by this module.
pub type CResult<T> = std::result::Result<T, ClientError>;

/// Re-export so callers do not need to import `aether_common::Result`.
pub type RResult<T> = Result<T>;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn not_running_is_detected() {
        let err = Client::connect(Path::new("/run/aether/definitely-not-here.sock"),
                                  Duration::from_millis(100));
        assert!(matches!(err, Err(ClientError::NotRunning)));
    }

    #[test]
    fn client_error_display() {
        assert_eq!(ClientError::NotRunning.to_string(), "aetherd is not running");
        assert!(ClientError::Remote {
            kind: ErrorKind::Permission,
            message: "no".into()
        }
        .to_string()
        .contains("permission"));
    }
}
