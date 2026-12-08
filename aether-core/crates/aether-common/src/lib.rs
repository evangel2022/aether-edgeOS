//! Aether-EdgeOS shared foundation types.
//!
//! This crate is deliberately dependency-light: it defines the error model,
//! the protocol version, and the common identifiers used by every other
//! Aether component. It must not pull in OS-specific code so that the TUI,
//! the daemon and the libraries can all share it.

#![deny(unsafe_op_in_unsafe_fn)]
#![warn(missing_docs)]

pub mod error;
pub mod ids;
pub mod time;

pub use error::{AetherError, ErrorKind, Result};
pub use ids::{ComponentId, RequestId, ServiceName, SessionId};
pub use time::{Duration, Instant, Timestamp};

/// Semantic version of the Aether IPC protocol.
///
/// `PROTOCOL_MAJOR` must match between client and daemon. `PROTOCOL_MINOR`
/// may differ: a newer minor is backwards compatible, an older one is
/// accepted with degraded features.
pub const PROTOCOL_MAJOR: u16 = 1;

/// Minor protocol revision. Increment when adding backwards-compatible
/// requests, events or fields.
pub const PROTOCOL_MINOR: u16 = 0;

/// Human-readable OS name.
pub const OS_NAME: &str = "Aether-EdgeOS";

/// OS release identifier for this development stage.
pub const OS_VERSION: &str = "AEOS-002";

/// Default runtime directory for sockets and pid files.
pub const RUNTIME_DIR: &str = "/run/aether";

/// Default configuration directory.
pub const CONFIG_DIR: &str = "/etc/aether";

/// Default state directory.
pub const STATE_DIR: &str = "/var/lib/aether";

/// Path of the daemon control socket.
pub const CONTROL_SOCKET: &str = "/run/aether/aetherd.sock";

/// True if `peer_major` is compatible with this build.
#[must_use]
pub const fn protocol_compatible(peer_major: u16) -> bool {
    peer_major == PROTOCOL_MAJOR
}

/// Renders a `major.minor` protocol string.
#[must_use]
pub fn protocol_version_string() -> String {
    format!("{PROTOCOL_MAJOR}.{PROTOCOL_MINOR}")
}
