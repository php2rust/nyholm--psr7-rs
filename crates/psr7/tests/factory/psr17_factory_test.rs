//! Port of tests/Factory/Psr17FactoryTest.php.
//!
//! `createResponse(200)` (one argument) is `create_response(200, None)`.
//!
//! Upstream: nyholm/psr7 tests/Factory/Psr17FactoryTest.php

use nyholm_psr7::Psr17Factory;
use php_value::PhpString;
use psr_http_factory::ResponseFactoryInterface;
use psr_http_message::ResponseInterface;

#[test]
fn test_create_response() {
    let factory = Psr17Factory;
    let r = factory.create_response(200, None);
    assert_eq!(r.get_reason_phrase(), PhpString::from("OK"));
    let r = factory.create_response(200, Some(b""));
    assert_eq!(r.get_reason_phrase(), PhpString::from(""));
    let r = factory.create_response(200, Some(b"Foo"));
    assert_eq!(r.get_reason_phrase(), PhpString::from("Foo"));

    // Test for non-standard response codes
    let r = factory.create_response(567, None);
    assert_eq!(r.get_reason_phrase(), PhpString::from(""));
    let r = factory.create_response(567, Some(b""));
    assert_eq!(r.get_status_code(), 567);
    assert_eq!(r.get_reason_phrase(), PhpString::from(""));
    let r = factory.create_response(567, Some(b"Foo"));
    assert_eq!(r.get_status_code(), 567);
    assert_eq!(r.get_reason_phrase(), PhpString::from("Foo"));
}
