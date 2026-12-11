//! Port of Request.php and RequestTrait.php: an outgoing request.
//!
//! The PSR-7 trait methods cannot throw where upstream throws (an invalid
//! request target or protocol version, or a `Host` header that the new
//! URI makes invalid); there, the inherent `try_*` methods give the
//! exception, and the trait methods keep the request unchanged.
//!
//! Upstream: nyholm/psr7 src/Request.php src/RequestTrait.php

use std::ptr;

use php_value::{PhpArray, PhpString, Thrown, Value};
use psr_http_factory::UriArg;
use psr_http_message::{
    HeaderValue, Headers, MessageInterface, RequestInterface, Stream as PsrStream, Uri as PsrUri,
};

use crate::exception;
use crate::message_trait::{self, MessageState, header_value_to_value};
use crate::stream::{Stream, StreamBody};
use crate::uri::Uri;

/// `Nyholm\Psr7\Request`.
#[derive(Clone)]
#[expect(
    clippy::struct_field_names,
    reason = "upstream's property is $requestTarget"
)]
pub struct Request {
    message: MessageState,
    method: PhpString,
    request_target: Option<PhpString>,
    uri: PsrUri,
}

/// `assertMethod($method)`: an RFC 7230 token.
fn assert_method(method: &[u8]) -> Result<(), Thrown> {
    if message_trait::is_token(method) {
        return Ok(());
    }
    Err(exception::invalid_argument(
        "Method must be a valid HTTP token",
    ))
}

/// The `$body` of a constructor: `''` and `null` give no body.
pub fn body_stream(body: Option<StreamBody>) -> Option<PsrStream> {
    match body? {
        StreamBody::String(s) if s.as_bytes().is_empty() => None,
        body => Some(Stream::create(body)),
    }
}

impl Request {
    /// `Nyholm\Psr7\Request`.
    pub const CLASS: &'static str = "Nyholm\\Psr7\\Request";

    /// `new Request($method, $uri, $headers, $body, $version)`. PHP's
    /// defaults: `[]`, `null` and `'1.1'`.
    pub fn new(
        method: &[u8],
        uri: UriArg,
        headers: &PhpArray,
        body: Option<StreamBody>,
        version: &[u8],
    ) -> Result<Self, Thrown> {
        let uri = match uri {
            UriArg::Uri(uri) => uri,
            UriArg::String(uri) => Uri::new(uri.as_bytes())?,
        };
        assert_method(method)?;
        let mut request = Self {
            message: MessageState::default(),
            method: method.into(),
            request_target: None,
            uri,
        };
        request.message.set_headers(headers)?;
        message_trait::assert_protocol_version(version)?;
        request.message.set_protocol(version);
        if !request.message.has_header(b"Host") {
            request.update_host_from_uri()?;
        }
        if let Some(body) = body_stream(body) {
            request.message.set_body(body);
        }
        Ok(request)
    }

    /// `new Request($method, $uri)`.
    pub fn create(method: &[u8], uri: impl Into<UriArg>) -> Result<Self, Thrown> {
        Self::new(method, uri.into(), &PhpArray::new(), None, b"1.1")
    }

    fn with_message(&self, message: MessageState) -> Self {
        Self {
            message,
            ..self.clone()
        }
    }

    /// `updateHostFromUri()`.
    fn update_host_from_uri(&mut self) -> Result<(), Thrown> {
        let mut host = self.uri.get_host().as_bytes().to_vec();
        if host.is_empty() {
            return Ok(());
        }
        if let Some(port) = self.uri.get_port() {
            host.extend(format!(":{port}").bytes());
        }
        self.message.set_host_header(&host)
    }

    /// `withRequestTarget()`, with its exception for a target with white
    /// space.
    pub fn try_with_request_target(&self, request_target: &[u8]) -> Result<Self, Thrown> {
        if request_target
            .iter()
            .any(|b| b.is_ascii_whitespace() || *b == 0x0b)
        {
            return Err(exception::invalid_argument(
                "Invalid request target provided; cannot contain whitespace",
            ));
        }
        Ok(Self {
            request_target: Some(request_target.into()),
            ..self.clone()
        })
    }

    /// `withProtocolVersion()`, with its exception for an invalid version.
    pub fn try_with_protocol_version(&self, version: &[u8]) -> Result<Self, Thrown> {
        Ok(self
            .message
            .with_protocol_version(version)?
            .map_or_else(|| self.clone(), |message| self.with_message(message)))
    }

    /// `withUri()`, with the exception of an invalid `Host` header.
    pub fn try_with_uri(&self, uri: PsrUri, preserve_host: bool) -> Result<Self, Thrown> {
        if ptr::addr_eq(&raw const *uri, &raw const *self.uri) {
            return Ok(self.clone());
        }
        let mut new = Self {
            uri,
            ..self.clone()
        };
        if !preserve_host || !self.message.has_header(b"Host") {
            new.update_host_from_uri()?;
        }
        Ok(new)
    }

    /// `withHeader($header, $value)` with any PHP value (a number is a
    /// string there).
    pub fn try_with_header(&self, name: &[u8], value: &Value) -> Result<Self, Thrown> {
        Ok(self.with_message(self.message.with_header(name, value)?))
    }

    /// `withAddedHeader($header, $value)` with any PHP value.
    pub fn try_with_added_header(&self, name: &[u8], value: &Value) -> Result<Self, Thrown> {
        Ok(self.with_message(self.message.with_added_header(name, value)?))
    }
}

impl MessageInterface for Request {
    fn get_protocol_version(&self) -> PhpString {
        self.message.protocol_version()
    }

    fn with_protocol_version(&self, version: &[u8]) -> Self {
        self.try_with_protocol_version(version)
            .unwrap_or_else(|_| self.clone())
    }

    fn get_headers(&self) -> Headers {
        self.message.headers()
    }

    fn has_header(&self, name: &[u8]) -> bool {
        self.message.has_header(name)
    }

    fn get_header(&self, name: &[u8]) -> Vec<PhpString> {
        self.message.header(name)
    }

    fn get_header_line(&self, name: &[u8]) -> PhpString {
        self.message.header_line(name)
    }

    fn with_header(&self, name: &[u8], value: HeaderValue) -> Result<Self, Thrown> {
        self.try_with_header(name, &header_value_to_value(value))
    }

    fn with_added_header(&self, name: &[u8], value: HeaderValue) -> Result<Self, Thrown> {
        self.try_with_added_header(name, &header_value_to_value(value))
    }

    fn without_header(&self, name: &[u8]) -> Self {
        self.message
            .without_header(name)
            .map_or_else(|| self.clone(), |message| self.with_message(message))
    }

    fn get_body(&self) -> PsrStream {
        self.message.body()
    }

    fn with_body(&self, body: PsrStream) -> Result<Self, Thrown> {
        if self.message.is_same_body(&body) {
            return Ok(self.clone());
        }
        Ok(self.with_message(self.message.with_body(body)))
    }
}

impl RequestInterface for Request {
    fn get_request_target(&self) -> PhpString {
        if let Some(target) = &self.request_target {
            return target.clone();
        }
        let mut target = self.uri.get_path().as_bytes().to_vec();
        if target.is_empty() {
            target.push(b'/');
        }
        let query = self.uri.get_query();
        if !query.as_bytes().is_empty() {
            target.push(b'?');
            target.extend_from_slice(query.as_bytes());
        }
        target.into()
    }

    fn with_request_target(&self, request_target: &[u8]) -> Self {
        self.try_with_request_target(request_target)
            .unwrap_or_else(|_| self.clone())
    }

    fn get_method(&self) -> PhpString {
        self.method.clone()
    }

    fn with_method(&self, method: &[u8]) -> Result<Self, Thrown> {
        assert_method(method)?;
        Ok(Self {
            method: method.into(),
            ..self.clone()
        })
    }

    fn get_uri(&self) -> PsrUri {
        self.uri.clone()
    }

    fn with_uri(&self, uri: PsrUri, preserve_host: bool) -> Self {
        self.try_with_uri(uri, preserve_host)
            .unwrap_or_else(|_| self.clone())
    }
}
