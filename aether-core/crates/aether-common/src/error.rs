//! Unified error model for Aether-EdgeOS.
//!
//! Every Aether component returns [`AetherError`]. This gives one place to
//! define how failures are categorised, how they are reported to the user,
//! and how they are mapped onto IPC error responses.
//!
//! Design notes:
//! * No dependency on `thiserror`/`anyhow` — the surface is small enough that
//!   hand-written `Display`/`Error` impls keep the dependency tree minimal,
//!   which matters for image size.
//! * `ErrorKind` is the stable, machine-readable part; messages are for
//!   humans and may change.

use core::fmt;

/// Coarse failure category, stable across releases and safe to match on.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum ErrorKind {
    /// The caller passed invalid arguments.
    Invalid = 0,
    /// A configuration file or value is missing or malformed.
    Config = 1,
    /// An I/O operation failed (read, write, connect, ...).
    Io = 2,
    /// A protocol framing or encoding problem.
    Protocol = 3,
    /// The peer is not permitted to perform the operation.
    Permission = 4,
    /// The requested entity does not exist.
    NotFound = 5,
    /// The operation timed out.
    Timeout = 6,
    /// The subsystem is temporarily unavailable (e.g. still starting).
    Unavailable = 7,
    /// The operation is not supported by this build.
    Unsupported = 8,
    /// An invariant was violated; indicates a bug.
    Internal = 9,
}

impl ErrorKind {
    /// Short stable identifier used on the wire.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Invalid => "invalid",
            Self::Config => "config",
            Self::Io => "io",
            Self::Protocol => "protocol",
            Self::Permission => "permission",
            Self::NotFound => "not_found",
            Self::Timeout => "timeout",
            Self::Unavailable => "unavailable",
            Self::Unsupported => "unsupported",
            Self::Internal => "internal",
        }
    }

    /// Parses a wire identifier back into an `ErrorKind`.
    #[must_use]
    pub fn from_str_opt(s: &str) -> Option<Self> {
        Some(match s {
            "invalid" => Self::Invalid,
            "config" => Self::Config,
            "io" => Self::Io,
            "protocol" => Self::Protocol,
            "permission" => Self::Permission,
            "not_found" => Self::NotFound,
            "timeout" => Self::Timeout,
            "unavailable" => Self::Unavailable,
            "unsupported" => Self::Unsupported,
            "internal" => Self::Internal,
            _ => return None,
        })
    }

    /// True when retrying the same request may succeed later.
    #[must_use]
    pub const fn is_retryable(self) -> bool {
        matches!(self, Self::Timeout | Self::Unavailable | Self::Io)
    }
}

/// The Aether error type.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AetherError {
    kind: ErrorKind,
    message: String,
    /// Optional detail that must not be shown to unprivileged users
    /// (paths, peer addresses, upstream diagnostics).
    detail: Option<String>,
}

impl AetherError {
    /// Creates an error with a message.
    pub fn new(kind: ErrorKind, message: impl Into<String>) -> Self {
        Self { kind, message: message.into(), detail: None }
    }

    /// Attaches non-user-facing diagnostic detail.
    #[must_use]
    pub fn with_detail(mut self, detail: impl Into<String>) -> Self {
        self.detail = Some(detail.into());
        self
    }

    /// Invalid argument/request.
    pub fn invalid(msg: impl Into<String>) -> Self {
        Self::new(ErrorKind::Invalid, msg)
    }

    /// Configuration problem.
    pub fn config(msg: impl Into<String>) -> Self {
        Self::new(ErrorKind::Config, msg)
    }

    /// I/O problem.
    pub fn io(msg: impl Into<String>) -> Self {
        Self::new(ErrorKind::Io, msg)
    }

    /// Protocol/framing problem.
    pub fn protocol(msg: impl Into<String>) -> Self {
        Self::new(ErrorKind::Protocol, msg)
    }

    /// Permission denied.
    pub fn permission(msg: impl Into<String>) -> Self {
        Self::new(ErrorKind::Permission, msg)
    }

    /// Entity not found.
    pub fn not_found(msg: impl Into<String>) -> Self {
        Self::new(ErrorKind::NotFound, msg)
    }

    /// Operation timed out.
    pub fn timeout(msg: impl Into<String>) -> Self {
        Self::new(ErrorKind::Timeout, msg)
    }

    /// Temporarily unavailable.
    pub fn unavailable(msg: impl Into<String>) -> Self {
        Self::new(ErrorKind::Unavailable, msg)
    }

    /// Not supported in this build.
    pub fn unsupported(msg: impl Into<String>) -> Self {
        Self::new(ErrorKind::Unsupported, msg)
    }

    /// Internal invariant violation.
    pub fn internal(msg: impl Into<String>) -> Self {
        Self::new(ErrorKind::Internal, msg)
    }

    /// The stable category.
    #[must_use]
    pub const fn kind(&self) -> ErrorKind {
        self.kind
    }

    /// The human-readable message (safe to display).
    #[must_use]
    pub fn message(&self) -> &str {
        &self.message
    }

    /// Diagnostic detail, if any. Not shown to unprivileged users.
    #[must_use]
    pub fn detail(&self) -> Option<&str> {
        self.detail.as_deref()
    }

    /// Display form including detail, for logs.
    #[must_use]
    pub fn full_message(&self) -> String {
        match &self.detail {
            Some(d) => format!("{}: {d}", self.message),
            None => self.message.clone(),
        }
    }
}

impl fmt::Display for AetherError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "[{}] {}", self.kind.as_str(), self.message)
    }
}

impl std::error::Error for AetherError {}

impl From<std::io::Error> for AetherError {
    fn from(e: std::io::Error) -> Self {
        use std::io::ErrorKind as K;
        let kind = match e.kind() {
            K::NotFound => ErrorKind::NotFound,
            K::PermissionDenied => ErrorKind::Permission,
            K::TimedOut => ErrorKind::Timeout,
            K::InvalidInput => ErrorKind::Invalid,
            K::WouldBlock => ErrorKind::Unavailable,
            K::Unsupported => ErrorKind::Unsupported,
            _ => ErrorKind::Io,
        };
        Self { kind, message: e.to_string(), detail: None }
    }
}

impl From<core::num::ParseIntError> for AetherError {
    fn from(e: core::num::ParseIntError) -> Self {
        Self::invalid(e.to_string())
    }
}

/// Convenient result alias.
pub type Result<T> = core::result::Result<T, AetherError>;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kind_roundtrip() {
        for k in [
            ErrorKind::Invalid,
            ErrorKind::Config,
            ErrorKind::Io,
            ErrorKind::Protocol,
            ErrorKind::Permission,
            ErrorKind::NotFound,
            ErrorKind::Timeout,
            ErrorKind::Unavailable,
            ErrorKind::Unsupported,
            ErrorKind::Internal,
        ] {
            assert_eq!(ErrorKind::from_str_opt(k.as_str()), Some(k));
        }
        assert_eq!(ErrorKind::from_str_opt("nonsense"), None);
    }

    #[test]
    fn retryable_classification() {
        assert!(ErrorKind::Timeout.is_retryable());
        assert!(ErrorKind::Unavailable.is_retryable());
        assert!(ErrorKind::Io.is_retryable());
        assert!(!ErrorKind::Permission.is_retryable());
        assert!(!ErrorKind::Invalid.is_retryable());
    }

    #[test]
    fn display_includes_kind() {
        let e = AetherError::permission("denied").with_detail("/dev/mem");
        assert_eq!(format!("{e}"), "[permission] denied");
        assert_eq!(e.full_message(), "denied: /dev/mem");
        assert_eq!(e.detail(), Some("/dev/mem"));
    }

    #[test]
    fn io_error_mapping() {
        let e: AetherError = std::io::Error::new(std::io::ErrorKind::NotFound, "x").into();
        assert_eq!(e.kind(), ErrorKind::NotFound);
        let e: AetherError = std::io::Error::new(std::io::ErrorKind::PermissionDenied, "x").into();
        assert_eq!(e.kind(), ErrorKind::Permission);
    }
}
