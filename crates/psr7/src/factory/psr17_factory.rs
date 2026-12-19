//! Port of Factory/Psr17Factory.php: the PSR-17 factories for requests,
//! server requests, responses, streams, uploaded files and URIs.
//!
//! Upstream: nyholm/psr7 src/Factory/Psr17Factory.php

use std::sync;

use php_value::stream::{self, Resource};
use php_value::{PhpArray, Thrown, Value};
use psr_http_factory::{
    RequestFactoryInterface, ResponseFactoryInterface, ServerRequestFactoryInterface,
    StreamFactoryInterface, UploadedFileFactoryInterface, UriArg, UriFactoryInterface,
};
use psr_http_message::{Stream as PsrStream, UploadedFile as PsrUploadedFile, Uri as PsrUri};

use crate::exception;
use crate::request::Request;
use crate::response::Response;
use crate::server_request::ServerRequest;
use crate::stream::Stream;
use crate::uploaded_file::{StreamOrFile, UploadedFile};
use crate::uri::Uri;

/// `Nyholm\Psr7\Factory\Psr17Factory`.
#[derive(Debug, Clone, Copy, Default)]
pub struct Psr17Factory;

impl Psr17Factory {
    /// `Nyholm\Psr7\Factory\Psr17Factory`.
    pub const CLASS: &'static str = "Nyholm\\Psr7\\Factory\\Psr17Factory";
}

impl RequestFactoryInterface for Psr17Factory {
    type Request = Request;

    fn create_request(&self, method: &[u8], uri: UriArg) -> Result<Request, Thrown> {
        Request::new(method, uri, &PhpArray::new(), None, b"1.1")
    }
}

impl ResponseFactoryInterface for Psr17Factory {
    type Response = Response;

    /// `createResponse($code, $reasonPhrase)`: only a call without the
    /// reason phrase (`None`, `func_num_args() < 2`) gets the standard
    /// phrase. A code outside 100..599 is kept, as upstream keeps it.
    fn create_response(&self, code: i64, reason_phrase: Option<&[u8]>) -> Response {
        Response::new(code, &PhpArray::new(), None, b"1.1", reason_phrase).unwrap_or_else(|_| {
            // Only an invalid reason phrase throws in PHP (a TypeError-free
            // call cannot give an invalid version or headers here); keep the
            // code with an empty phrase, as the trait cannot throw.
            Response::new(code, &PhpArray::new(), None, b"1.1", Some(b""))
                .unwrap_or_else(|_| Response::create())
        })
    }
}

impl Psr17Factory {
    /// `createResponse()`, with the `InvalidArgumentException` of an
    /// invalid reason phrase.
    pub fn try_create_response(
        code: i64,
        reason_phrase: Option<&[u8]>,
    ) -> Result<Response, Thrown> {
        Response::new(code, &PhpArray::new(), None, b"1.1", reason_phrase)
    }
}

impl StreamFactoryInterface for Psr17Factory {
    fn create_stream(&self, content: &[u8]) -> PsrStream {
        Stream::create(content)
    }

    fn create_stream_from_file(&self, filename: &[u8], mode: &[u8]) -> Result<PsrStream, Thrown> {
        if filename.is_empty() {
            return Err(exception::runtime("Path cannot be empty"));
        }
        let _ = stream::take_warnings();
        match stream::fopen(filename, mode) {
            Ok(Some(resource)) => Ok(Stream::create(resource)),
            opened => {
                if !matches!(mode.first(), Some(b'r' | b'w' | b'a' | b'x' | b'c')) {
                    return Err(exception::invalid_argument(format!(
                        "The mode \"{}\" is invalid.",
                        String::from_utf8_lossy(mode)
                    )));
                }
                let message = match opened {
                    Err(unsupported) => unsupported.0,
                    Ok(_) => stream::take_warnings().pop().unwrap_or_default(),
                };
                Err(exception::runtime(format!(
                    "The file \"{}\" cannot be opened: {message}",
                    String::from_utf8_lossy(filename)
                )))
            }
        }
    }

    fn create_stream_from_resource(&self, resource: Resource) -> PsrStream {
        Stream::create(resource)
    }
}

impl UriFactoryInterface for Psr17Factory {
    fn create_uri(&self, uri: &[u8]) -> Result<PsrUri, Thrown> {
        Uri::new(uri)
    }
}

impl UploadedFileFactoryInterface for Psr17Factory {
    #[expect(
        clippy::disallowed_types,
        reason = "a PSR-7 uploaded file is a shared handle (psr_http_message::UploadedFile)"
    )]
    fn create_uploaded_file(
        &self,
        stream: PsrStream,
        size: Option<i64>,
        error: i64,
        client_filename: Option<&[u8]>,
        client_media_type: Option<&[u8]>,
    ) -> Result<PsrUploadedFile, Thrown> {
        let size = match size {
            Some(size) => Some(size),
            None => stream.get_size()?,
        }
        .map_or(Value::Null, Value::Int);
        let text = |s: Option<&[u8]>| s.map_or(Value::Null, |s| Value::String(s.into()));
        Ok(sync::Arc::new(UploadedFile::new(
            StreamOrFile::Stream(stream),
            &size,
            &Value::Int(error),
            &text(client_filename),
            &text(client_media_type),
        )?))
    }
}

impl ServerRequestFactoryInterface for Psr17Factory {
    type ServerRequest = ServerRequest;

    fn create_server_request(
        &self,
        method: &[u8],
        uri: UriArg,
        server_params: PhpArray,
    ) -> Result<ServerRequest, Thrown> {
        ServerRequest::new(method, uri, &PhpArray::new(), None, b"1.1", server_params)
    }
}
