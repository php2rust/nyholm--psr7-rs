//! The tests of nyholm/psr7, one binary.
//!
//! Upstream: none

#![expect(clippy::unwrap_used, reason = "tests")]
#![expect(
    clippy::disallowed_types,
    reason = "PSR-7 streams and URIs are Arc handles: the tests build and compare them"
)]

mod support;

mod factory;
mod request_test;
mod response_test;
mod server_request_test;
mod stream_test;
mod uploaded_file_test;
mod uri_test;
