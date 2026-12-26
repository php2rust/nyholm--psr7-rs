//! Port of tests/Factory/HttplugFactoryTest.php.
//!
//! `assertInstanceOf(StreamInterface)` and `assertInstanceOf(UriInterface)`
//! hold by type: the factory returns psr-http-message's handles.
//!
//! Upstream: nyholm/psr7 tests/Factory/HttplugFactoryTest.php

use php2rs_compatibility_tools::value::error_handler::{self, E_USER_DEPRECATED};
use php2rs_compatibility_tools::value::{PhpString, php_array};
use php2rs_nyholm_psr7::HttplugFactory;
use psr_http_message::{MessageInterface, RequestInterface, ResponseInterface};

#[test]
fn test_create_request() {
    let factory = HttplugFactory;
    let r = factory
        .create_request(
            b"POST",
            "https://nyholm.tech".into(),
            &php_array!["Content-Type" => "text/html"],
            Some("foobar".into()),
            b"2.0",
        )
        .unwrap();
    assert_eq!(PhpString::from("POST"), r.get_method());
    assert_eq!(
        PhpString::from("https://nyholm.tech"),
        r.get_uri().to_php_string()
    );
    assert_eq!(PhpString::from("2.0"), r.get_protocol_version());
    assert_eq!(
        PhpString::from("foobar"),
        r.get_body().to_php_string().unwrap()
    );

    let headers = r.get_headers();
    assert_eq!(2, headers.len()); // Including HOST
    let content_type = headers
        .iter()
        .find(|(name, _)| name.as_bytes() == b"Content-Type")
        .unwrap();
    assert_eq!(PhpString::from("text/html"), content_type.1[0]);
}

#[test]
fn test_create_response() {
    let factory = HttplugFactory;
    let r = factory
        .create_response(
            217,
            Some(b"Perfect"),
            &php_array!["Content-Type" => "text/html"],
            Some("foobar".into()),
            b"2.0",
        )
        .unwrap();
    assert_eq!(217, r.get_status_code());
    assert_eq!(PhpString::from("Perfect"), r.get_reason_phrase());
    assert_eq!(PhpString::from("2.0"), r.get_protocol_version());
    assert_eq!(
        PhpString::from("foobar"),
        r.get_body().to_php_string().unwrap()
    );

    let headers = r.get_headers();
    assert_eq!(1, headers.len());
    let content_type = headers
        .iter()
        .find(|(name, _)| name.as_bytes() == b"Content-Type")
        .unwrap();
    assert_eq!(PhpString::from("text/html"), content_type.1[0]);
}

#[test]
fn test_create_stream() {
    let factory = HttplugFactory;
    let stream = factory.create_stream(Some("foobar".into())).unwrap();
    assert_eq!(PhpString::from("foobar"), stream.to_php_string().unwrap());
}

#[test]
fn test_create_uri() {
    let factory = HttplugFactory;
    let uri = factory
        .create_uri("https://nyholm.tech/foo".into())
        .unwrap();
    assert_eq!(
        PhpString::from("https://nyholm.tech/foo"),
        uri.to_php_string()
    );
}

/// The notice of the class file, `@trigger_error()`, reaches a handler once.
#[test]
fn the_first_use_raises_the_deprecation_notice() {
    let ((), errors) = error_handler::collect(|| {
        HttplugFactory.create_stream(None).unwrap();
        HttplugFactory.create_stream(None).unwrap();
    });

    assert_eq!(1, errors.len());
    assert_eq!(E_USER_DEPRECATED, errors[0].level.constant());
    assert_eq!(
        PhpString::from(
            "Class \"Nyholm\\Psr7\\Factory\\HttplugFactory\" is deprecated since version 1.8, use \"Nyholm\\Psr7\\Factory\\Psr17Factory\" instead."
        ),
        errors[0].message
    );
}
