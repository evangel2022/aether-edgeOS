//! Wire protocol: framing, message kinds, and the `key=value` payload codec.

use std::collections::BTreeMap;
use std::fmt;

use aether_common::{AetherError, ErrorKind, RequestId, ServiceName};

/// Hard upper bound on a single frame payload (guards against a hostile or
/// corrupt length prefix causing a huge allocation).
pub const MAX_FRAME: usize = 1 << 20; // 1 MiB

/// Frame kind. Encoded as a single byte.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum Kind {
    /// Client -> daemon request.
    Request = 1,
    /// Daemon -> client successful response.
    Response = 2,
    /// Daemon -> client error response.
    Error = 3,
    /// Daemon -> client asynchronous event.
    Event = 4,
    /// Liveness probe.
    Ping = 5,
    /// Reply to [`Kind::Ping`].
    Pong = 6,
}

impl Kind {
    /// Parses a byte into a `Kind`.
    pub fn from_u8(b: u8) -> Result<Self, DecodeError> {
        Ok(match b {
            1 => Self::Request,
            2 => Self::Response,
            3 => Self::Error,
            4 => Self::Event,
            5 => Self::Ping,
            6 => Self::Pong,
            other => return Err(DecodeError::UnknownKind(other)),
        })
    }
}

/// A decoded frame.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Frame {
    /// Frame kind.
    pub kind: Kind,
    /// Raw UTF-8 payload.
    pub payload: String,
}

impl Frame {
    /// Builds a frame with an arbitrary payload.
    #[must_use]
    pub fn new(kind: Kind, payload: impl Into<String>) -> Self {
        Self { kind, payload: payload.into() }
    }
}

/// Protocol decoding failure.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DecodeError {
    /// Not enough bytes yet.
    Incomplete,
    /// Length prefix exceeds [`MAX_FRAME`].
    FrameTooLarge(usize),
    /// Kind byte is not recognised.
    UnknownKind(u8),
    /// Payload is not valid UTF-8.
    BadUtf8,
    /// Payload does not match the expected shape.
    Malformed(String),
}

impl fmt::Display for DecodeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Incomplete => f.write_str("incomplete frame"),
            Self::FrameTooLarge(n) => write!(f, "frame too large: {n} bytes"),
            Self::UnknownKind(b) => write!(f, "unknown frame kind {b}"),
            Self::BadUtf8 => f.write_str("payload is not valid UTF-8"),
            Self::Malformed(m) => write!(f, "malformed payload: {m}"),
        }
    }
}

impl std::error::Error for DecodeError {}

impl From<DecodeError> for AetherError {
    fn from(e: DecodeError) -> Self {
        AetherError::protocol(e.to_string())
    }
}

/// Serialises a frame to bytes: `len:u32 | kind:u8 | payload`.
#[must_use]
pub fn encode_frame(kind: Kind, payload: &str) -> Vec<u8> {
    let mut out = Vec::with_capacity(5 + payload.len());
    out.extend_from_slice(&(payload.len() as u32).to_be_bytes());
    out.push(kind as u8);
    out.extend_from_slice(payload.as_bytes());
    out
}

/// Tries to decode one frame from the front of `buf`.
///
/// On success returns the frame and the number of bytes consumed, so the
/// caller can drain a stream incrementally.
pub fn decode_frame(buf: &[u8]) -> Result<(Frame, usize), DecodeError> {
    if buf.len() < 5 {
        return Err(DecodeError::Incomplete);
    }
    let len = u32::from_be_bytes([buf[0], buf[1], buf[2], buf[3]]) as usize;
    if len > MAX_FRAME {
        return Err(DecodeError::FrameTooLarge(len));
    }
    let total = 5 + len;
    if buf.len() < total {
        return Err(DecodeError::Incomplete);
    }
    let kind = Kind::from_u8(buf[4])?;
    let payload = core::str::from_utf8(&buf[5..total])
        .map_err(|_| DecodeError::BadUtf8)?
        .to_owned();
    Ok((Frame { kind, payload }, total))
}

// ---------------------------------------------------------------------------
// Fields codec:  key=value, one per line. Values are percent-escaped for
// `%`, newline and `=` so arbitrary strings survive the round trip.
// ---------------------------------------------------------------------------

/// Escapes a value for the line-oriented field encoding.
#[must_use]
pub fn escape(v: &str) -> String {
    let mut out = String::with_capacity(v.len());
    for c in v.chars() {
        match c {
            '%' => out.push_str("%25"),
            '\n' => out.push_str("%0A"),
            '\r' => out.push_str("%0D"),
            '=' => out.push_str("%3D"),
            _ => out.push(c),
        }
    }
    out
}

/// Reverses [`escape`].
#[must_use]
pub fn unescape(v: &str) -> String {
    let mut out = String::with_capacity(v.len());
    let bytes = v.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            let hex = &v[i + 1..i + 3];
            if let Ok(b) = u8::from_str_radix(hex, 16) {
                match b {
                    b'%' => out.push('%'),
                    b'\n' => out.push('\n'),
                    b'\r' => out.push('\r'),
                    b'=' => out.push('='),
                    _ => {
                        out.push('%');
                        i += 1;
                        continue;
                    }
                }
                i += 3;
                continue;
            }
        }
        // Copy the whole UTF-8 char.
        let ch = v[i..].chars().next().unwrap_or('\u{FFFD}');
        out.push(ch);
        i += ch.len_utf8();
    }
    out
}

/// A flat ordered map of string fields.
pub type Fields = BTreeMap<String, String>;

/// Parses `key=value` lines into a map.
pub fn parse_fields(payload: &str) -> Result<Fields, DecodeError> {
    let mut map = Fields::new();
    for line in payload.lines() {
        if line.is_empty() {
            continue;
        }
        let Some((k, v)) = line.split_once('=') else {
            return Err(DecodeError::Malformed(format!(
                "expected key=value, got {line:?}"
            )));
        };
        map.insert(k.to_owned(), unescape(v));
    }
    Ok(map)
}

/// Renders a map back to `key=value` lines.
#[must_use]
pub fn render_fields<K, V, I>(pairs: I) -> String
where
    K: AsRef<str>,
    V: AsRef<str>,
    I: IntoIterator<Item = (K, V)>,
{
    let mut out = String::new();
    for (k, v) in pairs {
        out.push_str(k.as_ref());
        out.push('=');
        out.push_str(&escape(v.as_ref()));
        out.push('\n');
    }
    out
}

// ---------------------------------------------------------------------------
// Requests / responses / events
// ---------------------------------------------------------------------------

/// Every request the daemon understands.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Method {
    // ---- informational ----
    /// Daemon and OS identity (`id`, `version`, `protocol`, `uptime`).
    Info,
    /// CPU / memory / load snapshot.
    SystemSnapshot,
    /// Per-process list (bounded).
    ProcessList,
    /// Device inventory.
    DeviceList,
    /// Network interfaces and addresses.
    NetworkList,
    /// Mounted filesystems and block devices.
    StorageList,
    // ---- service management (privileged) ----
    /// Supervised service states.
    ServiceList,
    /// Start a service by name.
    ServiceStart(ServiceName),
    /// Stop a service by name.
    ServiceStop(ServiceName),
    /// Restart a service by name.
    ServiceRestart(ServiceName),
    // ---- settings / diagnostics ----
    /// Effective configuration (redacted).
    SettingsGet,
    /// Recent log records.
    LogTail(usize),
    /// Daemon health (used by the TUI watchdog).
    Health,
}

impl Method {
    /// Stable wire name.
    #[must_use]
    pub fn name(&self) -> &'static str {
        match self {
            Self::Info => "info",
            Self::SystemSnapshot => "system.snapshot",
            Self::ProcessList => "process.list",
            Self::DeviceList => "device.list",
            Self::NetworkList => "network.list",
            Self::StorageList => "storage.list",
            Self::ServiceList => "service.list",
            Self::ServiceStart(_) => "service.start",
            Self::ServiceStop(_) => "service.stop",
            Self::ServiceRestart(_) => "service.restart",
            Self::SettingsGet => "settings.get",
            Self::LogTail(_) => "log.tail",
            Self::Health => "health",
        }
    }

    /// True when the operation mutates system state and therefore requires
    /// elevated privileges.
    #[must_use]
    pub fn is_privileged(&self) -> bool {
        matches!(
            self,
            Self::ServiceStart(_) | Self::ServiceStop(_) | Self::ServiceRestart(_)
        )
    }

    /// The service name argument, if any.
    #[must_use]
    pub fn service_arg(&self) -> Option<ServiceName> {
        match self {
            Self::ServiceStart(s) | Self::ServiceStop(s) | Self::ServiceRestart(s) => Some(*s),
            _ => None,
        }
    }
}

/// A client request.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Request {
    /// Correlation id.
    pub id: RequestId,
    /// Operation.
    pub method: Method,
}

impl Request {
    /// Creates a request.
    #[must_use]
    pub fn new(id: RequestId, method: Method) -> Self {
        Self { id, method }
    }

    /// Encodes to a frame payload.
    #[must_use]
    pub fn encode(&self) -> String {
        let mut pairs: Vec<(String, String)> =
            vec![("id".into(), self.id.value().to_string()), ("method".into(), self.method.name().into())];
        if let Some(s) = self.method.service_arg() {
            pairs.push(("service".into(), s.as_str().to_owned()));
        }
        if let Method::LogTail(n) = self.method {
            pairs.push(("lines".into(), n.to_string()));
        }
        render_fields(pairs)
    }

    /// Decodes from a frame payload.
    pub fn decode(payload: &str) -> Result<Self, DecodeError> {
        let f = parse_fields(payload)?;
        let id: u64 = f
            .get("id")
            .ok_or_else(|| DecodeError::Malformed("missing id".into()))?
            .parse()
            .map_err(|_| DecodeError::Malformed("bad id".into()))?;
        let name = f
            .get("method")
            .ok_or_else(|| DecodeError::Malformed("missing method".into()))?;

        let service = || -> Result<ServiceName, DecodeError> {
            let s = f
                .get("service")
                .ok_or_else(|| DecodeError::Malformed("missing service".into()))?;
            ServiceName::new(s).map_err(|e| DecodeError::Malformed(e.message().to_owned()))
        };

        let method = match name.as_str() {
            "info" => Method::Info,
            "system.snapshot" => Method::SystemSnapshot,
            "process.list" => Method::ProcessList,
            "device.list" => Method::DeviceList,
            "network.list" => Method::NetworkList,
            "storage.list" => Method::StorageList,
            "service.list" => Method::ServiceList,
            "service.start" => Method::ServiceStart(service()?),
            "service.stop" => Method::ServiceStop(service()?),
            "service.restart" => Method::ServiceRestart(service()?),
            "settings.get" => Method::SettingsGet,
            "log.tail" => {
                let n = f.get("lines").and_then(|v| v.parse().ok()).unwrap_or(64);
                Method::LogTail(n)
            }
            "health" => Method::Health,
            other => return Err(DecodeError::Malformed(format!("unknown method {other:?}"))),
        };
        Ok(Self { id: RequestId(id), method })
    }
}

/// A response body.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Response {
    /// Correlation id, echoed from the request.
    pub id: RequestId,
    /// Either the rendered data or an error.
    pub body: Body,
}

/// Response body variants.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Body {
    /// Success carrying rendered rows.
    Ok(String),
    /// Failure carrying a stable kind and message.
    Err {
        /// Error category.
        kind: ErrorKind,
        /// Human-readable message.
        message: String,
    },
}

impl Response {
    /// Successful response.
    #[must_use]
    pub fn ok(id: RequestId, data: impl Into<String>) -> Self {
        Self { id, body: Body::Ok(data.into()) }
    }

    /// Error response.
    #[must_use]
    pub fn err(id: RequestId, kind: ErrorKind, message: impl Into<String>) -> Self {
        Self { id, body: Body::Err { kind, message: message.into() } }
    }

    /// True when this is a success response.
    #[must_use]
    pub fn is_ok(&self) -> bool {
        matches!(self.body, Body::Ok(_))
    }

    /// Success payload, if any.
    #[must_use]
    pub fn data(&self) -> Option<&str> {
        match &self.body {
            Body::Ok(d) => Some(d),
            Body::Err { .. } => None,
        }
    }

    /// Encodes to a frame.
    #[must_use]
    pub fn encode(&self) -> Frame {
        match &self.body {
            Body::Ok(d) => Frame::new(
                Kind::Response,
                render_fields([
                    ("id".to_string(), self.id.value().to_string()),
                    ("data".to_string(), d.clone()),
                ]),
            ),
            Body::Err { kind, message } => Frame::new(
                Kind::Error,
                render_fields([
                    ("id".to_string(), self.id.value().to_string()),
                    ("kind".to_string(), kind.as_str().to_string()),
                    ("message".to_string(), message.clone()),
                ]),
            ),
        }
    }

    /// Decodes a frame.
    pub fn decode(frame: &Frame) -> Result<Self, DecodeError> {
        let f = parse_fields(&frame.payload)?;
        let id: u64 = f
            .get("id")
            .ok_or_else(|| DecodeError::Malformed("missing id".into()))?
            .parse()
            .map_err(|_| DecodeError::Malformed("bad id".into()))?;
        let id = RequestId(id);
        match frame.kind {
            Kind::Response => Ok(Self::ok(id, f.get("data").cloned().unwrap_or_default())),
            Kind::Error => {
                let kind = f
                    .get("kind")
                    .and_then(|k| ErrorKind::from_str_opt(k))
                    .unwrap_or(ErrorKind::Internal);
                Ok(Self::err(id, kind, f.get("message").cloned().unwrap_or_default()))
            }
            other => Err(DecodeError::Malformed(format!("unexpected kind {other:?}"))),
        }
    }
}

/// An asynchronous notification pushed by the daemon.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Event {
    /// A supervised service changed state.
    ServiceState {
        /// Service name.
        service: String,
        /// New state.
        state: String,
    },
    /// A monitor sample is ready (clients may also poll).
    Sample,
    /// The daemon is about to shut down.
    Shutdown,
}

impl Event {
    /// Stable wire name.
    #[must_use]
    pub fn name(&self) -> &'static str {
        match self {
            Self::ServiceState { .. } => "service-state",
            Self::Sample => "sample",
            Self::Shutdown => "shutdown",
        }
    }

    /// Encodes to a frame.
    #[must_use]
    pub fn encode(&self) -> Frame {
        match self {
            Self::ServiceState { service, state } => Frame::new(
                Kind::Event,
                render_fields([
                    ("event".to_string(), self.name().to_string()),
                    ("service".to_string(), service.clone()),
                    ("state".to_string(), state.clone()),
                ]),
            ),
            other => Frame::new(
                Kind::Event,
                render_fields([("event".to_string(), other.name().to_string())]),
            ),
        }
    }

    /// Decodes a frame.
    pub fn decode(frame: &Frame) -> Result<Self, DecodeError> {
        let f = parse_fields(&frame.payload)?;
        match f.get("event").map(String::as_str) {
            Some("service-state") => Ok(Self::ServiceState {
                service: f.get("service").cloned().unwrap_or_default(),
                state: f.get("state").cloned().unwrap_or_default(),
            }),
            Some("sample") => Ok(Self::Sample),
            Some("shutdown") => Ok(Self::Shutdown),
            other => Err(DecodeError::Malformed(format!("unknown event {other:?}"))),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn frame_roundtrip() {
        let bytes = encode_frame(Kind::Request, "id=1\nmethod=info\n");
        let (frame, used) = decode_frame(&bytes).unwrap();
        assert_eq!(used, bytes.len());
        assert_eq!(frame.kind, Kind::Request);
        assert_eq!(frame.payload, "id=1\nmethod=info\n");
    }

    #[test]
    fn incomplete_frames_reported() {
        assert_eq!(decode_frame(&[0, 0, 0]), Err(DecodeError::Incomplete));
        let bytes = encode_frame(Kind::Ping, "abc");
        assert_eq!(decode_frame(&bytes[..6]), Err(DecodeError::Incomplete));
    }

    #[test]
    fn oversized_frame_rejected() {
        let mut bytes = (MAX_FRAME as u32 + 1).to_be_bytes().to_vec();
        bytes.push(Kind::Request as u8);
        assert!(matches!(decode_frame(&bytes), Err(DecodeError::FrameTooLarge(_))));
    }

    #[test]
    fn escape_roundtrip() {
        for s in ["plain", "with=equals", "with\nnewline", "100% sure", "ünïcode"] {
            assert_eq!(unescape(&escape(s)), s, "roundtrip failed for {s:?}");
        }
    }

    #[test]
    fn request_roundtrip_all_methods() {
        let svc = ServiceName::new("aetherd").unwrap();
        let methods = [
            Method::Info,
            Method::SystemSnapshot,
            Method::ProcessList,
            Method::DeviceList,
            Method::NetworkList,
            Method::StorageList,
            Method::ServiceList,
            Method::ServiceStart(svc),
            Method::ServiceStop(svc),
            Method::ServiceRestart(svc),
            Method::SettingsGet,
            Method::LogTail(32),
            Method::Health,
        ];
        for m in methods {
            let req = Request::new(RequestId(7), m.clone());
            let decoded = Request::decode(&req.encode()).unwrap();
            assert_eq!(decoded, req, "roundtrip failed for {m:?}");
        }
    }

    #[test]
    fn privileged_methods_are_flagged() {
        let svc = ServiceName::new("x").unwrap();
        assert!(Method::ServiceStart(svc).is_privileged());
        assert!(Method::ServiceStop(svc).is_privileged());
        assert!(!Method::Info.is_privileged());
        assert!(!Method::ProcessList.is_privileged());
    }

    #[test]
    fn response_roundtrip_ok_and_error() {
        let ok = Response::ok(RequestId(1), "a=b\n");
        let f = ok.encode();
        assert_eq!(f.kind, Kind::Response);
        assert_eq!(Response::decode(&f).unwrap(), ok);

        let err = Response::err(RequestId(2), ErrorKind::Permission, "nope");
        let f = err.encode();
        assert_eq!(f.kind, Kind::Error);
        let decoded = Response::decode(&f).unwrap();
        assert!(!decoded.is_ok());
        assert_eq!(decoded.id, RequestId(2));
    }

    #[test]
    fn event_roundtrip() {
        let ev = Event::ServiceState { service: "aetherd".into(), state: "running".into() };
        assert_eq!(Event::decode(&ev.encode()).unwrap(), ev);
        assert_eq!(Event::decode(&Event::Shutdown.encode()).unwrap(), Event::Shutdown);
    }

    #[test]
    fn malformed_payloads_rejected() {
        assert!(Request::decode("garbage").is_err());
        assert!(Request::decode("id=1\nmethod=nonexistent\n").is_err());
        assert!(Request::decode("id=notanumber\nmethod=info\n").is_err());
    }
}
