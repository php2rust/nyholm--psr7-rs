//! Port of tests/ServerRequestTest.php.
//!
//! Upstream: nyholm/psr7 tests/ServerRequestTest.php

use std::sync::Arc;

use php2rs_compatibility_tools::value::{Key, PhpArray, Value};
use php2rs_nyholm_psr7::{ServerRequest, UploadedFile};
use psr_http_message::{
    MessageInterface, RequestInterface, ServerRequestInterface, UploadedFile as PsrUploadedFile,
    UploadedFileEntry,
};

use crate::support::assert_throws;

fn request(uri: &str) -> ServerRequest {
    ServerRequest::create(b"GET", uri).unwrap()
}

fn params() -> PhpArray {
    let mut params = PhpArray::new();
    params.insert("name", Value::from("value"));
    params
}

#[test]
fn test_constructor_rejects_invalid_method() {
    assert_throws(
        ServerRequest::create(b"GET\r\nX: y", "/"),
        "InvalidArgumentException",
    );
}

#[test]
fn test_with_method_rejects_invalid_method() {
    assert_throws(
        request("/").with_method(b"GET\n"),
        "InvalidArgumentException",
    );
}

#[test]
fn test_constructor_rejects_invalid_version() {
    assert_throws(
        ServerRequest::new(
            b"GET",
            "/".into(),
            &PhpArray::new(),
            None,
            b"1.1\r\nX: y",
            PhpArray::new(),
        ),
        "InvalidArgumentException",
    );
}

#[test]
fn test_with_protocol_version_rejects_invalid_version() {
    assert_throws(
        request("/").with_protocol_version(b"1.1\n"),
        "InvalidArgumentException",
    );
}

#[test]
fn test_uploaded_files() {
    let request1 = request("/");
    let file: PsrUploadedFile = Arc::new(UploadedFile::create("test", 123, 0).unwrap());
    let files = vec![(Key::from("file"), UploadedFileEntry::File(file.clone()))];

    let request2 = request1.with_uploaded_files(files).unwrap();

    let same_file = match request2.get_uploaded_files().as_slice() {
        [(key, UploadedFileEntry::File(got))] => {
            *key == Key::from("file") && Arc::ptr_eq(got, &file)
        }
        _ => false,
    };
    assert_eq!(
        (true, true),
        (request1.get_uploaded_files().is_empty(), same_file)
    );
}

#[test]
fn test_server_params() {
    let request =
        ServerRequest::new(b"GET", "/".into(), &PhpArray::new(), None, b"1.1", params()).unwrap();

    assert_eq!(params(), request.get_server_params());
}

#[test]
fn test_cookie_params() {
    let request1 = request("/");

    let request2 = request1.with_cookie_params(params());

    assert_eq!(
        (PhpArray::new(), params()),
        (request1.get_cookie_params(), request2.get_cookie_params())
    );
}

#[test]
fn test_query_params() {
    let request0 = request("/");
    let request1 = request("/?foo=bar");

    let request2 = request1.with_query_params(params());

    let mut foo = PhpArray::new();
    foo.insert("foo", Value::from("bar"));
    assert_eq!(
        (PhpArray::new(), foo, params()),
        (
            request0.get_query_params(),
            request1.get_query_params(),
            request2.get_query_params()
        )
    );
}

#[test]
fn test_parsed_body() {
    let request1 = request("/");

    let request2 = request1.with_parsed_body(Value::Array(params())).unwrap();

    assert_eq!(
        (Value::Null, Value::Array(params())),
        (request1.get_parsed_body(), request2.get_parsed_body())
    );
}

#[test]
fn test_attributes() {
    let request1 = request("/");

    let request2 = request1.with_attribute(b"name", Value::from("value"));
    let request3 = request2.with_attribute(b"other", Value::from("otherValue"));
    let request4 = request3.without_attribute(b"other");

    let mut both = params();
    both.insert("other", Value::from("otherValue"));
    assert_eq!(
        (
            PhpArray::new(),
            Value::Null,
            Value::from("something"),
            Value::from("value"),
            params(),
            both,
            params()
        ),
        (
            request1.get_attributes(),
            request1.get_attribute(b"name", Value::Null),
            request1.get_attribute(b"name", Value::from("something")),
            request2.get_attribute(b"name", Value::Null),
            request2.get_attributes(),
            request3.get_attributes(),
            request4.get_attributes()
        )
    );
}

#[test]
fn test_null_attribute() {
    let request = request("/").with_attribute(b"name", Value::Null);

    let request_without_attribute = request.without_attribute(b"name");

    let mut null = PhpArray::new();
    null.insert("name", Value::Null);
    assert_eq!(
        (
            null,
            Value::Null,
            PhpArray::new(),
            Value::from("different-default")
        ),
        (
            request.get_attributes(),
            request.get_attribute(b"name", Value::from("different-default")),
            request_without_attribute.get_attributes(),
            request_without_attribute.get_attribute(b"name", Value::from("different-default"))
        )
    );
}

#[test]
fn server_request_keeps_the_message() {
    let request = request("http://example.com/")
        .with_protocol_version(b"1.0")
        .unwrap();

    assert_eq!(
        ("1.0".into(), "example.com".into(), "/".into()),
        (
            request.get_protocol_version(),
            request.get_header_line(b"Host"),
            request.get_request_target()
        )
    );
}
