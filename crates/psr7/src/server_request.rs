//! Port of ServerRequest.php: a request as a server receives it.
//!
//! The message and request parts are a [`Request`]'s; the server
//! parameters, cookies, query, uploaded files, parsed body and attributes
//! are kept beside it.
//!
//! Upstream: nyholm/psr7 src/ServerRequest.php

use php_value::vars::parse_str;
use php_value::{Key, PhpArray, PhpString, Thrown, Value};
use psr_http_factory::UriArg;
use psr_http_message::{
    HeaderValue, Headers, MessageInterface, RequestInterface, ServerRequestInterface,
    Stream as PsrStream, UploadedFiles, Uri as PsrUri,
};

use crate::exception;
use crate::request::Request;
use crate::stream::StreamBody;

/// `Nyholm\Psr7\ServerRequest`.
#[derive(Clone)]
pub struct ServerRequest {
    request: Request,
    attributes: PhpArray,
    cookie_params: PhpArray,
    parsed_body: Value,
    query_params: PhpArray,
    server_params: PhpArray,
    uploaded_files: UploadedFiles,
}

impl ServerRequest {
    /// `Nyholm\Psr7\ServerRequest`.
    pub const CLASS: &'static str = "Nyholm\\Psr7\\ServerRequest";

    /// `new ServerRequest($method, $uri, $headers, $body, $version,
    /// $serverParams)`. PHP's defaults: `[]`, `null`, `'1.1'` and `[]`.
    pub fn new(
        method: &[u8],
        uri: UriArg,
        headers: &PhpArray,
        body: Option<StreamBody>,
        version: &[u8],
        server_params: PhpArray,
    ) -> Result<Self, Thrown> {
        let request = Request::new(method, uri, headers, body, version)?;
        let query_params = parse_str(request.get_uri().get_query().as_bytes());
        Ok(Self {
            request,
            attributes: PhpArray::new(),
            cookie_params: PhpArray::new(),
            parsed_body: Value::Null,
            query_params,
            server_params,
            uploaded_files: UploadedFiles::new(),
        })
    }

    /// `new ServerRequest($method, $uri)`.
    pub fn create(method: &[u8], uri: impl Into<UriArg>) -> Result<Self, Thrown> {
        Self::new(
            method,
            uri.into(),
            &PhpArray::new(),
            None,
            b"1.1",
            PhpArray::new(),
        )
    }

    fn with_request(&self, request: Request) -> Self {
        Self {
            request,
            ..self.clone()
        }
    }

    /// `withProtocolVersion()`, with its exception for an invalid version.
    pub fn try_with_protocol_version(&self, version: &[u8]) -> Result<Self, Thrown> {
        Ok(self.with_request(self.request.try_with_protocol_version(version)?))
    }

    /// `withRequestTarget()`, with its exception for a target with white
    /// space.
    pub fn try_with_request_target(&self, request_target: &[u8]) -> Result<Self, Thrown> {
        Ok(self.with_request(self.request.try_with_request_target(request_target)?))
    }

    /// `withUri()`, with the exception of an invalid `Host` header.
    pub fn try_with_uri(&self, uri: PsrUri, preserve_host: bool) -> Result<Self, Thrown> {
        Ok(self.with_request(self.request.try_with_uri(uri, preserve_host)?))
    }

    /// `withHeader($header, $value)` with any PHP value.
    pub fn try_with_header(&self, name: &[u8], value: &Value) -> Result<Self, Thrown> {
        Ok(self.with_request(self.request.try_with_header(name, value)?))
    }

    /// `withAddedHeader($header, $value)` with any PHP value.
    pub fn try_with_added_header(&self, name: &[u8], value: &Value) -> Result<Self, Thrown> {
        Ok(self.with_request(self.request.try_with_added_header(name, value)?))
    }
}

impl MessageInterface for ServerRequest {
    fn get_protocol_version(&self) -> PhpString {
        self.request.get_protocol_version()
    }

    fn with_protocol_version(&self, version: &[u8]) -> Self {
        self.with_request(self.request.with_protocol_version(version))
    }

    fn get_headers(&self) -> Headers {
        self.request.get_headers()
    }

    fn has_header(&self, name: &[u8]) -> bool {
        self.request.has_header(name)
    }

    fn get_header(&self, name: &[u8]) -> Vec<PhpString> {
        self.request.get_header(name)
    }

    fn get_header_line(&self, name: &[u8]) -> PhpString {
        self.request.get_header_line(name)
    }

    fn with_header(&self, name: &[u8], value: HeaderValue) -> Result<Self, Thrown> {
        Ok(self.with_request(self.request.with_header(name, value)?))
    }

    fn with_added_header(&self, name: &[u8], value: HeaderValue) -> Result<Self, Thrown> {
        Ok(self.with_request(self.request.with_added_header(name, value)?))
    }

    fn without_header(&self, name: &[u8]) -> Self {
        self.with_request(self.request.without_header(name))
    }

    fn get_body(&self) -> PsrStream {
        self.request.get_body()
    }

    fn with_body(&self, body: PsrStream) -> Result<Self, Thrown> {
        Ok(self.with_request(self.request.with_body(body)?))
    }
}

impl RequestInterface for ServerRequest {
    fn get_request_target(&self) -> PhpString {
        self.request.get_request_target()
    }

    fn with_request_target(&self, request_target: &[u8]) -> Self {
        self.with_request(self.request.with_request_target(request_target))
    }

    fn get_method(&self) -> PhpString {
        self.request.get_method()
    }

    fn with_method(&self, method: &[u8]) -> Result<Self, Thrown> {
        Ok(self.with_request(self.request.with_method(method)?))
    }

    fn get_uri(&self) -> PsrUri {
        self.request.get_uri()
    }

    fn with_uri(&self, uri: PsrUri, preserve_host: bool) -> Self {
        self.with_request(self.request.with_uri(uri, preserve_host))
    }
}

impl ServerRequestInterface for ServerRequest {
    fn get_server_params(&self) -> PhpArray {
        self.server_params.clone()
    }

    fn get_cookie_params(&self) -> PhpArray {
        self.cookie_params.clone()
    }

    fn with_cookie_params(&self, cookies: PhpArray) -> Self {
        Self {
            cookie_params: cookies,
            ..self.clone()
        }
    }

    fn get_query_params(&self) -> PhpArray {
        self.query_params.clone()
    }

    fn with_query_params(&self, query: PhpArray) -> Self {
        Self {
            query_params: query,
            ..self.clone()
        }
    }

    fn get_uploaded_files(&self) -> UploadedFiles {
        self.uploaded_files.clone()
    }

    fn with_uploaded_files(&self, uploaded_files: UploadedFiles) -> Result<Self, Thrown> {
        Ok(Self {
            uploaded_files,
            ..self.clone()
        })
    }

    fn get_parsed_body(&self) -> Value {
        self.parsed_body.clone()
    }

    fn with_parsed_body(&self, data: Value) -> Result<Self, Thrown> {
        if !matches!(data, Value::Array(_) | Value::Object(_) | Value::Null) {
            return Err(exception::invalid_argument(
                "First parameter to withParsedBody MUST be object, array or null",
            ));
        }
        Ok(Self {
            parsed_body: data,
            ..self.clone()
        })
    }

    fn get_attributes(&self) -> PhpArray {
        self.attributes.clone()
    }

    fn get_attribute(&self, name: &[u8], default: Value) -> Value {
        self.attributes
            .get(&Key::from(PhpString::from(name)))
            .cloned()
            .unwrap_or(default)
    }

    fn with_attribute(&self, name: &[u8], value: Value) -> Self {
        let mut new = self.clone();
        new.attributes
            .insert(Key::from(PhpString::from(name)), value);
        new
    }

    fn without_attribute(&self, name: &[u8]) -> Self {
        let mut new = self.clone();
        new.attributes.remove(&Key::from(PhpString::from(name)));
        new
    }
}
