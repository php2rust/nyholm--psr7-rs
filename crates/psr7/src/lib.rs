//! An unofficial Rust port of [nyholm/psr7](https://github.com/Nyholm/psr7)
//! 1.8.3: small, strict PSR-7 HTTP messages and their PSR-17 factory.
//!
//! ```
//! # use psr_http_message as php2rs_php_fig_http_message;
//! use php2rs_nyholm_psr7::Request;
//! use php2rs_php_fig_http_message::{MessageInterface, RequestInterface};
//!
//! let request = Request::create(b"GET", "https://example.com/search?q=rust")?;
//! assert_eq!(request.get_header_line(b"host"), "example.com");
//! assert_eq!(request.get_request_target(), "/search?q=rust");
//!
//! // A `with*()` method gives a changed copy.
//! let post = request.with_method(b"POST")?;
//! assert_eq!(post.get_method(), "POST");
//! assert_eq!(request.get_method(), "GET");
//! # Ok::<(), php2rs_compatibility_tools::value::Thrown>(())
//! ```
//!
//! The [list of differences from PHP][differences] is in the repository.
//!
//! [differences]: https://github.com/php2rust/nyholm--psr7-rs/blob/main/docs/differences.md
//!
//! PHP strings are bytes; requests and responses are values whose
//! `with*()` methods return a copy, and streams and URIs are the shared
//! handles of php2rs-php-fig-http-message ([`Stream`](psr_http_message::Stream),
//! [`Uri`](psr_http_message::Uri)), so `===` on them is `Arc::ptr_eq`. A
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
