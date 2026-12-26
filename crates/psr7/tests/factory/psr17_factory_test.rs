//! Port of tests/Factory/Psr17FactoryTest.php.
//!
//! `createResponse(200)` (one argument) is `create_response(200, None)`.
//!
//! Upstream: nyholm/psr7 tests/Factory/Psr17FactoryTest.php

use php2rs_compatibility_tools::value::PhpString;
use php2rs_nyholm_psr7::Psr17Factory;
use psr_http_factory::ResponseFactoryInterface;
use psr_http_message::ResponseInterface;

#[test]
fn test_create_response() {
    let factory = Psr17Factory;
    let r = factory.create_response(200, None).unwrap();
    assert_eq!(r.get_reason_phrase(), PhpString::from("OK"));
    let r = factory.create_response(200, Some(b"")).unwrap();
    assert_eq!(r.get_reason_phrase(), PhpString::from(""));
    let r = factory.create_response(200, Some(b"Foo")).unwrap();
    assert_eq!(r.get_reason_phrase(), PhpString::from("Foo"));

    // Test for non-standard response codes
    let r = factory.create_response(567, None).unwrap();
    assert_eq!(r.get_reason_phrase(), PhpString::from(""));
    let r = factory.create_response(567, Some(b"")).unwrap();
    assert_eq!(r.get_status_code(), 567);
    assert_eq!(r.get_reason_phrase(), PhpString::from(""));
    let r = factory.create_response(567, Some(b"Foo")).unwrap();
    assert_eq!(r.get_status_code(), 567);
    assert_eq!(r.get_reason_phrase(), PhpString::from("Foo"));
}

/// Not in upstream's test: the exception of `new Response()` goes on.
#[test]
fn create_response_throws_for_an_invalid_reason_phrase() {
    let e = Psr17Factory.create_response(200, Some(b"a\r\nb")).err();
    assert_eq!(e.unwrap().class, "InvalidArgumentException");
}
