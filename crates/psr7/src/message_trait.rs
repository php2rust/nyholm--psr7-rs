//! Port of MessageTrait.php: the headers, protocol version and body that
//! [`Request`](crate::request::Request) and
//! [`Response`](crate::response::Response) share.
//!
//! The body is created on first use (`getBody()`), as upstream does; a
//! copy made before that gets its own body, one made after shares it.
//!
//! Upstream: nyholm/psr7 src/MessageTrait.php

use std::sync::{Arc, OnceLock};

use php2rs_compatibility_tools::value::{PhpArray, PhpString, Thrown, Value};
use psr_http_message::{HeaderValue, Headers, Stream as PsrStream};

use crate::exception;
use crate::stream::Stream;

/// `Header name must be an RFC 7230 compatible string`.
pub const INVALID_HEADER_NAME: &str = "Header name must be an RFC 7230 compatible string";

/// The state `MessageTrait` adds to a message.
pub struct MessageState {
    /// `$headers`: each name as given, with its values, in order.
    headers: Headers,
    /// `$headerNames`: the lowercase name of each header, with its name in
    /// `headers`.
    header_names: Vec<(Vec<u8>, PhpString)>,
    protocol: PhpString,
    stream: OnceLock<PsrStream>,
}

/// A copy shares the body with the original. A message that was not given
/// a body gets its empty body first, so that a copy (the `$this` that
/// `with*()` gives back when nothing changes) has the same stream.
impl Clone for MessageState {
    fn clone(&self) -> Self {
        let stream = OnceLock::new();
        let _ = stream.set(self.body());
        Self {
            headers: self.headers.clone(),
            header_names: self.header_names.clone(),
            protocol: self.protocol.clone(),
            stream,
        }
    }
}

impl Default for MessageState {
    fn default() -> Self {
        Self {
            headers: Vec::new(),
            header_names: Vec::new(),
            protocol: PhpString::from("1.1"),
            stream: OnceLock::new(),
        }
    }
}

/// A header value as the PHP value `withHeader()` gets.
pub fn header_value_to_value(value: HeaderValue) -> Value {
    match value {
        HeaderValue::One(value) => Value::String(value),
        HeaderValue::Many(values) => {
            Value::Array(PhpArray::list(values.into_iter().map(Value::String)))
        }
    }
}

/// `strtr($header, 'A..Z', 'a..z')`.
pub fn lower(name: &[u8]) -> Vec<u8> {
    name.to_ascii_lowercase()
}

/// ``preg_match("@^[!#$%&'*+.^_`|~0-9A-Za-z-]+$@D", $s)``: an RFC 7230
/// token.
pub fn is_token(s: &[u8]) -> bool {
    !s.is_empty()
        && s.iter().all(|b| {
            b.is_ascii_alphanumeric()
                || matches!(
                    b,
                    b'!' | b'#'
                        | b'$'
                        | b'%'
                        | b'&'
                        | b'\''
                        | b'*'
                        | b'+'
                        | b'.'
                        | b'^'
                        | b'_'
                        | b'`'
                        | b'|'
                        | b'~'
                        | b'-'
                )
        })
}

/// `preg_match("@^[ \t\x21-\x7E\x80-\xFF]*$@D", $s)`: a field value
/// (also a reason phrase).
pub fn is_field_value(s: &[u8]) -> bool {
    s.iter()
        .all(|b| matches!(b, b' ' | b'\t' | 0x21..=0x7E | 0x80..=0xFF))
}

impl MessageState {
    /// `getProtocolVersion()`.
    pub fn protocol_version(&self) -> PhpString {
        self.protocol.clone()
    }

    /// Sets the protocol version after [`assert_protocol_version`] (the
    /// constructors).
    pub fn set_protocol(&mut self, version: &[u8]) {
        self.protocol = PhpString::from(version);
    }

    /// `withProtocolVersion($version)`: `None` when the version is the
    /// same (upstream returns `$this`).
    pub fn with_protocol_version(&self, version: &[u8]) -> Result<Option<Self>, Thrown> {
        assert_protocol_version(version)?;
        if self.protocol.as_bytes() == version {
            return Ok(None);
        }
        let mut new = self.clone();
        new.protocol = PhpString::from(version);
        Ok(Some(new))
    }

    /// `getHeaders()`.
    pub fn headers(&self) -> Headers {
        self.headers.clone()
    }

    fn name_of(&self, normalized: &[u8]) -> Option<&PhpString> {
        self.header_names
            .iter()
            .find(|(n, _)| n == normalized)
            .map(|(_, name)| name)
    }

    fn values_of(&self, name: &PhpString) -> Option<&Vec<PhpString>> {
        self.headers.iter().find(|(n, _)| n == name).map(|(_, v)| v)
    }

    /// `hasHeader($header)`.
    pub fn has_header(&self, name: &[u8]) -> bool {
        self.name_of(&lower(name)).is_some()
    }

    /// `getHeader($header)`.
    pub fn header(&self, name: &[u8]) -> Vec<PhpString> {
        self.name_of(&lower(name))
            .and_then(|name| self.values_of(name))
            .cloned()
            .unwrap_or_default()
    }

    /// `getHeaderLine($header)`.
    pub fn header_line(&self, name: &[u8]) -> PhpString {
        let values = self.header(name);
        let values: Vec<&[u8]> = values.iter().map(PhpString::as_bytes).collect();
        PhpString::from(values.join(&b", "[..]))
    }

    /// `withHeader($header, $value)`.
    pub fn with_header(&self, name: &[u8], value: &Value) -> Result<Self, Thrown> {
        let value = validate_and_trim_header(name, value)?;
        let normalized = lower(name);
        let mut new = self.clone();
        if let Some(old) = new.name_of(&normalized).cloned() {
            new.headers.retain(|(n, _)| *n != old);
        }
        let name = PhpString::from(name);
        new.set_name(normalized, name.clone());
        new.headers.retain(|(n, _)| *n != name);
        new.headers.push((name, value));
        Ok(new)
    }

    fn set_name(&mut self, normalized: Vec<u8>, name: PhpString) {
        if let Some(entry) = self.header_names.iter_mut().find(|(n, _)| *n == normalized) {
            entry.1 = name;
        } else {
            self.header_names.push((normalized, name));
        }
    }

    /// `withAddedHeader($header, $value)`.
    pub fn with_added_header(&self, name: &[u8], value: &Value) -> Result<Self, Thrown> {
        if name.is_empty() {
            return Err(exception::invalid_argument(INVALID_HEADER_NAME));
        }
        let mut new = self.clone();
        new.add_header(name, value)?;
        Ok(new)
    }

    /// One entry of `setHeaders()`: adds the values to the header of that
    /// name, or adds the header.
    fn add_header(&mut self, name: &[u8], value: &Value) -> Result<(), Thrown> {
        let value = validate_and_trim_header(name, value)?;
        let normalized = lower(name);
        if let Some(existing) = self.name_of(&normalized).cloned() {
            if let Some((_, values)) = self.headers.iter_mut().find(|(n, _)| *n == existing) {
                values.extend(value);
            }
        } else {
            let name = PhpString::from(name);
            self.header_names.push((normalized, name.clone()));
            self.headers.retain(|(n, _)| *n != name);
            self.headers.push((name, value));
        }
        Ok(())
    }

    /// `withoutHeader($header)`: `None` when there is no such header
    /// (upstream returns `$this`).
    pub fn without_header(&self, name: &[u8]) -> Option<Self> {
        let normalized = lower(name);
        let name = self.name_of(&normalized)?.clone();
        let mut new = self.clone();
        new.headers.retain(|(n, _)| *n != name);
        new.header_names.retain(|(n, _)| *n != normalized);
        Some(new)
    }

    /// `getBody()`: the body, `Stream::create('')` until one is set.
    pub fn body(&self) -> PsrStream {
        self.stream.get_or_init(|| Stream::create("")).clone()
    }

    /// Whether `body` is the body already set (`$body === $this->stream`).
    #[expect(
        clippy::disallowed_types,
        reason = "stream identity is Arc identity (psr_http_message::Stream)"
    )]
    pub fn is_same_body(&self, body: &PsrStream) -> bool {
        self.stream.get().is_some_and(|s| Arc::ptr_eq(s, body))
    }

    /// `withBody($body)` once [`is_same_body`](Self::is_same_body) is
    /// false.
    #[must_use]
    pub fn with_body(&self, body: PsrStream) -> Self {
        let mut new = self.clone();
        new.set_body(body);
        new
    }

    /// Sets the body (the constructors' `$body`).
    pub fn set_body(&mut self, body: PsrStream) {
        self.stream = OnceLock::new();
        let _ = self.stream.set(body);
    }

    /// `setHeaders($headers)`: the constructors' `$headers`. An integer
    /// key (PHP's form of a numeric name) is its string.
    pub fn set_headers(&mut self, headers: &PhpArray) -> Result<(), Thrown> {
        for (key, value) in headers.iter() {
            let header = Value::from(key.clone()).to_php_string().unwrap_or_default();
            self.add_header(header.as_bytes(), value)?;
        }
        Ok(())
    }

    /// `updateHostFromUri()` once the host (with its port) is known: the
    /// `Host` header, first, under the name it already has.
    pub fn set_host_header(&mut self, host: &[u8]) -> Result<(), Thrown> {
        let host = validate_and_trim_header(b"Host", &Value::String(host.into()))?;
        let header = if let Some(name) = self.name_of(b"host") {
            name.clone()
        } else {
            let header = PhpString::from("Host");
            self.header_names.push((b"host".to_vec(), header.clone()));
            header
        };
        // `[$header => [$host]] + $this->headers`.
        self.headers.retain(|(n, _)| *n != header);
        self.headers.insert(0, (header, host));
        Ok(())
    }
}

/// `assertProtocolVersion($version)`: `preg_match('@^[0-9]+(?:\.[0-9]+)?$@D')`.
pub fn assert_protocol_version(version: &[u8]) -> Result<(), Thrown> {
    let digits = |s: &[u8]| !s.is_empty() && s.iter().all(u8::is_ascii_digit);
    let valid = version.iter().position(|b| *b == b'.').map_or_else(
        || digits(version),
        |dot| digits(&version[..dot]) && digits(&version[dot + 1..]),
    );
    if valid {
        return Ok(());
    }
    Err(exception::invalid_argument(
        "Protocol version must be a valid HTTP version number",
    ))
}

/// One value of `validateAndTrimHeader()`: a string or a number, made a
/// string, checked and trimmed of spaces and tabs.
fn trim_header_value(value: &Value) -> Result<PhpString, Thrown> {
    let invalid =
        || exception::invalid_argument("Header values must be RFC 7230 compatible strings");
    let value = match value {
        Value::String(_) | Value::Int(_) | Value::Float(_) => {
            value.to_php_string().ok_or_else(invalid)?
        }
        _ => return Err(invalid()),
    };
    let bytes = value.as_bytes();
    if !is_field_value(bytes) {
        return Err(invalid());
    }
    let start = bytes
        .iter()
        .position(|b| !matches!(b, b' ' | b'\t'))
        .unwrap_or(bytes.len());
    let end = bytes
        .iter()
        .rposition(|b| !matches!(b, b' ' | b'\t'))
        .map_or(start, |i| i + 1);
    Ok(PhpString::from(&bytes[start..end.max(start)]))
}

/// `validateAndTrimHeader($header, $values)`.
pub fn validate_and_trim_header(header: &[u8], values: &Value) -> Result<Vec<PhpString>, Thrown> {
    if !is_token(header) {
        return Err(exception::invalid_argument(INVALID_HEADER_NAME));
    }
    let Value::Array(values) = values else {
        return Ok(vec![trim_header_value(values)?]);
    };
    if values.is_empty() {
        return Err(exception::invalid_argument(
            "Header values must be a string or an array of strings, empty array given",
        ));
    }
    values.values().map(trim_header_value).collect()
}
