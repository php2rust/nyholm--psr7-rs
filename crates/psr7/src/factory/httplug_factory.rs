//! Port of Factory/HttplugFactory.php: the message, stream and URI
//! factories of php-http/message-factory, deprecated upstream since 1.8
//! in favour of [`Psr17Factory`](super::psr17_factory::Psr17Factory).
//!
//! php-http/message-factory has no port (upstream deprecated it), so the
//! factory has the methods of its three interfaces but implements no
//! trait. PHP raises the `E_USER_DEPRECATED` notice when it loads the class;
//! here the first method call of a thread does.
//!
//! Upstream: nyholm/psr7 src/Factory/HttplugFactory.php

use std::cell::Cell;

use php2rs_compatibility_tools::value::error_handler::{ErrorLevel, silence, trigger};
use php2rs_compatibility_tools::value::{PhpArray, PhpString, Thrown};
use psr_http_factory::UriArg;
use psr_http_message::{Stream as PsrStream, Uri as PsrUri};

use crate::request::Request;
use crate::response::Response;
use crate::stream::{Stream, StreamBody};
use crate::uri::Uri;

thread_local! {
    static LOADED: Cell<bool> = const { Cell::new(false) };
}

/// The notice that PHP raises when it loads the class: once for a thread.
fn load_class() -> Result<(), Thrown> {
    if LOADED.replace(true) {
        return Ok(());
    }
    let message = "Class \"Nyholm\\Psr7\\Factory\\HttplugFactory\" is deprecated since version 1.8, use \"Nyholm\\Psr7\\Factory\\Psr17Factory\" instead.";
    silence(|| trigger(ErrorLevel::UserDeprecated, message))
}

/// `Nyholm\Psr7\Factory\HttplugFactory`: deprecated; use
/// [`Psr17Factory`](crate::Psr17Factory).
#[derive(Debug, Clone, Copy, Default)]
pub struct HttplugFactory;

#[expect(clippy::unused_self, reason = "upstream's instance methods")]
impl HttplugFactory {
    /// `Nyholm\Psr7\Factory\HttplugFactory`.
    pub const CLASS: &'static str = "Nyholm\\Psr7\\Factory\\HttplugFactory";

    /// `createRequest($method, $uri, $headers, $body, $protocolVersion)`:
    /// `new Request(...)`. PHP's defaults are `[]`, `null` and `'1.1'`.
    pub fn create_request(
        self,
        method: &[u8],
        uri: UriArg,
        headers: &PhpArray,
        body: Option<StreamBody>,
        protocol_version: &[u8],
    ) -> Result<Request, Thrown> {
        load_class()?;
        Request::new(method, uri, headers, body, protocol_version)
    }

    /// `createResponse($statusCode, $reasonPhrase, $headers, $body,
    /// $version)`: `new Response(...)`; without a reason phrase (`None`),
    /// a standard status code gets its phrase. PHP's defaults are `200`,
    /// `null`, `[]`, `null` and `'1.1'`.
    pub fn create_response(
        self,
        status_code: i64,
        reason_phrase: Option<&[u8]>,
        headers: &PhpArray,
        body: Option<StreamBody>,
        version: &[u8],
    ) -> Result<Response, Thrown> {
        load_class()?;
        Response::new(status_code, headers, body, version, reason_phrase)
    }

    /// `createStream($body)`: `Stream::create($body ?? '')`.
    pub fn create_stream(self, body: Option<StreamBody>) -> Result<PsrStream, Thrown> {
        load_class()?;
        let body = body.unwrap_or_else(|| StreamBody::String(PhpString::default()));
        Ok(Stream::create(body))
    }

    /// `createUri($uri)`: a `UriInterface` as it is, else `new Uri($uri)`.
    pub fn create_uri(self, uri: UriArg) -> Result<PsrUri, Thrown> {
        load_class()?;
        match uri {
            UriArg::Uri(uri) => Ok(uri),
            UriArg::String(uri) => Uri::new(uri.as_bytes()),
        }
    }
}
