//! Port of nyholm/psr7: a small, strict PSR-7 implementation (requests,
//! server requests, responses, streams, uploaded files and URIs) and its
//! PSR-17 factory, and the deprecated `HttplugFactory`.
//!
//! PHP strings are bytes; requests and responses are values whose
//! `with*()` methods return a copy, and streams and URIs are the shared
//! handles of psr-http-message ([`psr_http_message::Stream`],
//! [`psr_http_message::Uri`]), so `===` on them is `Arc::ptr_eq`. A
//! `with*()` method that upstream answers with `$this` when nothing
//! changes gives the same handle back.
//!
//! nyholm/psr7 copyright (c) 2016 Tobias Nyholm; MIT.
//!
//! Upstream: none

#![forbid(unsafe_code)]

pub mod exception;
pub mod factory;
mod lock;
pub mod message_trait;
pub mod request;
pub mod response;
pub mod server_request;
pub mod stream;
pub mod uploaded_file;
pub mod uri;
mod zval_stream;

pub use factory::httplug_factory::HttplugFactory;
pub use factory::psr17_factory::Psr17Factory;
pub use request::Request;
pub use response::Response;
pub use server_request::ServerRequest;
pub use stream::{Stream, StreamBody};
pub use uploaded_file::{StreamOrFile, UploadedFile};
pub use uri::Uri;
