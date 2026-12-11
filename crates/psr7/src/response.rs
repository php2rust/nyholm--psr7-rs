//! Port of Response.php: a response, with the reason phrases of the
//! standard status codes.
//!
//! Upstream: nyholm/psr7 src/Response.php

use php_value::{PhpArray, PhpString, Thrown, Value};
use psr_http_message::{
    HeaderValue, Headers, MessageInterface, ResponseInterface, Stream as PsrStream,
};

use crate::exception;
use crate::message_trait::{self, MessageState, header_value_to_value};
use crate::request::body_stream;
use crate::stream::StreamBody;

/// `PHRASES[$code]`: the reason phrase of a standard status code.
pub const fn phrase(code: i64) -> Option<&'static str> {
    Some(match code {
        100 => "Continue",
        101 => "Switching Protocols",
        102 => "Processing",
        200 => "OK",
        201 => "Created",
        202 => "Accepted",
        203 => "Non-Authoritative Information",
        204 => "No Content",
        205 => "Reset Content",
        206 => "Partial Content",
        207 => "Multi-status",
        208 => "Already Reported",
        300 => "Multiple Choices",
        301 => "Moved Permanently",
        302 => "Found",
        303 => "See Other",
        304 => "Not Modified",
        305 => "Use Proxy",
        306 => "Switch Proxy",
        307 => "Temporary Redirect",
        400 => "Bad Request",
        401 => "Unauthorized",
        402 => "Payment Required",
        403 => "Forbidden",
        404 => "Not Found",
        405 => "Method Not Allowed",
        406 => "Not Acceptable",
        407 => "Proxy Authentication Required",
        408 => "Request Time-out",
        409 => "Conflict",
        410 => "Gone",
        411 => "Length Required",
        412 => "Precondition Failed",
        413 => "Request Entity Too Large",
        414 => "Request-URI Too Large",
        415 => "Unsupported Media Type",
        416 => "Requested range not satisfiable",
        417 => "Expectation Failed",
        418 => "I'm a teapot",
        422 => "Unprocessable Entity",
        423 => "Locked",
        424 => "Failed Dependency",
        425 => "Unordered Collection",
        426 => "Upgrade Required",
        428 => "Precondition Required",
        429 => "Too Many Requests",
        431 => "Request Header Fields Too Large",
        451 => "Unavailable For Legal Reasons",
        500 => "Internal Server Error",
        501 => "Not Implemented",
        502 => "Bad Gateway",
        503 => "Service Unavailable",
        504 => "Gateway Time-out",
        505 => "HTTP Version not supported",
        506 => "Variant Also Negotiates",
        507 => "Insufficient Storage",
        508 => "Loop Detected",
        511 => "Network Authentication Required",
        _ => return None,
    })
}

/// `assertReasonPhrase($reasonPhrase)`.
fn assert_reason_phrase(reason_phrase: &[u8]) -> Result<(), Thrown> {
    if message_trait::is_field_value(reason_phrase) {
        return Ok(());
    }
    Err(exception::invalid_argument(
        "Reason phrase must be a valid HTTP reason phrase",
    ))
}

/// `Nyholm\Psr7\Response`.
#[derive(Clone)]
pub struct Response {
    message: MessageState,
    reason_phrase: PhpString,
    status_code: i64,
}

impl Response {
    /// `Nyholm\Psr7\Response`.
    pub const CLASS: &'static str = "Nyholm\\Psr7\\Response";

    /// `new Response($status, $headers, $body, $version, $reason)`. PHP's
    /// defaults: `200`, `[]`, `null`, `'1.1'` and `null`. Without a
    /// reason, a standard status code gets its phrase.
    pub fn new(
        status: i64,
        headers: &PhpArray,
        body: Option<StreamBody>,
        version: &[u8],
        reason: Option<&[u8]>,
    ) -> Result<Self, Thrown> {
        let mut message = MessageState::default();
        if let Some(body) = body_stream(body) {
            message.set_body(body);
        }
        message.set_headers(headers)?;
        let reason_phrase: PhpString = match (reason, phrase(status)) {
            (None, Some(phrase)) => phrase.into(),
            (reason, _) => reason.unwrap_or_default().into(),
        };
        assert_reason_phrase(reason_phrase.as_bytes())?;
        message_trait::assert_protocol_version(version)?;
        message.set_protocol(version);
        Ok(Self {
            message,
            reason_phrase,
            status_code: status,
        })
    }

    /// `new Response()`: 200 OK.
    pub fn create() -> Self {
        Self {
            message: MessageState::default(),
            reason_phrase: "OK".into(),
            status_code: 200,
        }
    }

    fn with_message(&self, message: MessageState) -> Self {
        Self {
            message,
            ..self.clone()
        }
    }

    /// `withProtocolVersion()`, with its exception for an invalid version.
    pub fn try_with_protocol_version(&self, version: &[u8]) -> Result<Self, Thrown> {
        Ok(self
            .message
            .with_protocol_version(version)?
            .map_or_else(|| self.clone(), |message| self.with_message(message)))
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

impl MessageInterface for Response {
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

impl ResponseInterface for Response {
    fn get_status_code(&self) -> i64 {
        self.status_code
    }

    /// `withStatus($code, $reasonPhrase)`: an empty reason phrase gets the
    /// standard phrase of the code.
    fn with_status(&self, code: i64, reason_phrase: &[u8]) -> Result<Self, Thrown> {
        if !(100..=599).contains(&code) {
            return Err(exception::invalid_argument(format!(
                "Status code has to be an integer between 100 and 599. A status code of {code} was given"
            )));
        }
        let reason_phrase: PhpString = match (reason_phrase, phrase(code)) {
            (b"", Some(phrase)) => phrase.into(),
            (reason, _) => reason.into(),
        };
        assert_reason_phrase(reason_phrase.as_bytes())?;
        Ok(Self {
            status_code: code,
            reason_phrase,
            ..self.clone()
        })
    }

    fn get_reason_phrase(&self) -> PhpString {
        self.reason_phrase.clone()
    }
}
