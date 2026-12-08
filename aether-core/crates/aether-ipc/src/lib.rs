//! Aether IPC protocol.
//!
//! # Wire format
//!
//! Every message is a single frame:
//!
//! ```text
//! +--------+--------+------------------+-----------+
//! | len:u32 (big endian) | kind:u8        | payload   |
//! +--------+--------+------------------+-----------+
//! ```
//!
//! * `len` counts the payload bytes only.
//! * `kind` is one of [`Kind`].
//! * `payload` is UTF-8 text: a compact `key=value` / line-oriented encoding.
//!
//! The text encoding is chosen over JSON/protobuf because:
//! * the payloads are small and flat,
//! * it costs nothing to parse and keeps the binary tiny,
//! * transcripts are human-debuggable over a serial console.
//!
//! # Security
//!
//! The transport is a Unix domain socket in `/run/aether` (mode 0770, owned by
//! `root:aether`). The daemon additionally checks the peer's uid via
//! `SO_PEERCRED` before serving privileged requests — hiding UI elements is
//! never sufficient.

// `SO_PEERCRED` requires one tightly-scoped `getsockopt` call, so unsafe code
// is *denied by default* and allowed only in that single function via
// `#[allow(unsafe_code)]`. Everything else stays safe Rust.
#![deny(unsafe_code)]
#![warn(missing_docs)]

pub mod client;
pub mod protocol;
pub mod server;

pub use client::{Client, ClientError};
pub use protocol::{
    encode_frame, DecodeError, Event, Frame, Kind, Method, Request, Response, MAX_FRAME,
};
pub use server::{PeerCred, Server, ServerConfig, ROS_RUNTIME_GID};
