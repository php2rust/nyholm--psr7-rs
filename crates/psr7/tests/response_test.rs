//! Port of tests/ResponseTest.php.
//!
//! `assertSame($r, $r->with...())`: a response is a value here; "the same
//! instance" is a response with the same state and the same body handle
//! ([`assert_same_response`]). PHP's `int` parameters take numeric
//! strings (testStatusCanBeNumericString); here they are `i64`. Header
//! names that are not strings (`[]`, `false`, `stdClass`) cannot reach a
//! `&[u8]` parameter: those provider rows check the same message with an
//! empty name.
//!
//! Upstream: nyholm/psr7 tests/ResponseTest.php

use std::sync::Arc;

use php2rs_compatibility_tools::value::object::StdClass;
use php2rs_compatibility_tools::value::stream::Resource;
use php2rs_compatibility_tools::value::{PhpArray, PhpString, Thrown, Value, php_array};
use php2rs_nyholm_psr7::{Psr17Factory, Response, Stream};
use psr_http_factory::StreamFactoryInterface;
use psr_http_message::{
    HeaderValue, Headers, MessageInterface, ResponseInterface, Stream as PsrStream,
    StreamInterface, Whence,
};
use rstest::rstest;

use crate::support::{assert_thrown, assert_throws};

const INVALID: &str = "InvalidArgumentException";

fn new_response() -> Response {
    Response::create()
}

fn with(status: i64, headers: &PhpArray) -> Response {
    Response::new(status, headers, None, b"1.1", None).unwrap()
}

fn headers(entries: &[(&str, &[&str])]) -> Headers {
    entries
        .iter()
        .map(|(name, values)| {
            (
                PhpString::from(*name),
                values.iter().map(|v| PhpString::from(*v)).collect(),
            )
        })
        .collect()
}

fn strings(values: &[&str]) -> Vec<PhpString> {
    values.iter().map(|v| PhpString::from(*v)).collect()
}

/// `assertSame($a, $b)` for two responses.
#[track_caller]
pub fn assert_same_response(a: &Response, b: &Response) {
    assert!(Arc::ptr_eq(&a.get_body(), &b.get_body()));
    assert_eq!(
        (
            a.get_status_code(),
            a.get_reason_phrase(),
            a.get_protocol_version(),
            a.get_headers(),
        ),
        (
            b.get_status_code(),
            b.get_reason_phrase(),
            b.get_protocol_version(),
            b.get_headers(),
        )
    );
}

#[test]
fn test_constructor_rejects_trailing_line_feed_in_header() {
    assert_throws(
        Response::new(200, &php_array!["X-Test" => "a\n"], None, b"1.1", None),
        INVALID,
    );
}

#[test]
fn test_with_added_header_rejects_trailing_line_feed() {
    assert_throws(
        new_response().with_added_header(b"X-Test", "a\n".into()),
        INVALID,
    );
}

#[test]
fn test_array_header_rejects_trailing_line_feed() {
    assert_throws(
        new_response().with_header(b"X-Test", HeaderValue::Many(strings(&["a\n"]))),
        INVALID,
    );
}

#[rstest]
#[case::crlf_header("1.1\r\nX: y")]
#[case::lf("1.1\n")]
#[case::http_prefix("HTTP/1.1")]
#[case::empty("")]
#[case::trailing_space("1.1 ")]
#[case::no_minor("1.")]
#[case::no_major(".1")]
#[case::three_parts("1.1.1")]
fn test_constructor_rejects_invalid_version(#[case] version: &str) {
    assert_throws(
        Response::new(200, &PhpArray::new(), None, version.as_bytes(), None),
        INVALID,
    );
}

#[rstest]
#[case::crlf_header("1.1\r\nX: y")]
#[case::lf("1.1\n")]
#[case::http_prefix("HTTP/1.1")]
#[case::empty("")]
#[case::trailing_space("1.1 ")]
#[case::no_minor("1.")]
#[case::no_major(".1")]
#[case::three_parts("1.1.1")]
fn test_with_protocol_version_rejects_invalid_version(#[case] version: &str) {
    assert_throws(
        new_response().with_protocol_version(version.as_bytes()),
        INVALID,
    );
}

#[rstest]
#[case::v1000("1000")]
#[case::v1_1("1.1")]
#[case::v2("2")]
#[case::v3("3")]
fn test_valid_versions(#[case] version: &str) {
    assert_eq!(
        (
            Response::new(200, &PhpArray::new(), None, version.as_bytes(), None)
                .unwrap()
                .get_protocol_version(),
            new_response()
                .with_protocol_version(version.as_bytes())
                .unwrap()
                .get_protocol_version(),
        ),
        (PhpString::from(version), PhpString::from(version))
    );
}

#[rstest]
#[case::crlf_header(b"OK\r\nX: y")]
#[case::lf(b"OK\n")]
#[case::nul(b"OK\x00")]
#[case::unit_separator(b"OK\x1f")]
#[case::del(b"OK\x7f")]
fn test_constructor_rejects_invalid_reason(#[case] reason: &[u8]) {
    assert_throws(
        Response::new(200, &PhpArray::new(), None, b"1.1", Some(reason)),
        INVALID,
    );
}

#[rstest]
#[case::crlf_header(b"OK\r\nX: y")]
#[case::lf(b"OK\n")]
#[case::nul(b"OK\x00")]
#[case::unit_separator(b"OK\x1f")]
#[case::del(b"OK\x7f")]
fn test_with_status_rejects_invalid_reason(#[case] reason: &[u8]) {
    assert_throws(new_response().with_status(200, reason), INVALID);
}

#[test]
fn test_reason_allows_tab_and_obs_text() {
    let reason: &[u8] = b"OK\t\x80\xff";
    assert_eq!(
        (
            Response::new(200, &PhpArray::new(), None, b"1.1", Some(reason))
                .unwrap()
                .get_reason_phrase(),
            new_response()
                .with_status(200, reason)
                .unwrap()
                .get_reason_phrase(),
        ),
        (PhpString::from(reason), PhpString::from(reason))
    );
}

#[test]
fn test_default_constructor() {
    let r = new_response();
    assert_eq!(r.get_status_code(), 200);
    assert_eq!(r.get_protocol_version(), PhpString::from("1.1"));
    assert_eq!(r.get_reason_phrase(), PhpString::from("OK"));
    assert_eq!(r.get_headers(), Headers::new());
    assert_eq!(r.get_body().to_php_string().unwrap(), PhpString::from(""));
}

#[test]
fn test_default_constructor_seek_body() {
    let r = Response::new(200, &PhpArray::new(), Some("Hello".into()), b"1.1", None).unwrap();
    assert_eq!(r.get_status_code(), 200);
    assert_eq!(
        r.get_body().get_contents().unwrap(),
        PhpString::from("Hello")
    );
}

#[test]
fn test_can_construct_with_status_code() {
    let r = with(404, &PhpArray::new());
    assert_eq!(r.get_status_code(), 404);
    assert_eq!(r.get_reason_phrase(), PhpString::from("Not Found"));
}

#[test]
fn test_can_construct_with_undefined_status_code() {
    let r = with(999, &PhpArray::new());
    assert_eq!(r.get_status_code(), 999);
    assert_eq!(r.get_reason_phrase(), PhpString::from(""));
}

#[test]
fn test_can_construct_with_status_code_and_empty_reason() {
    let r = Response::new(404, &PhpArray::new(), None, b"1.1", Some(b"")).unwrap();
    assert_eq!(r.get_status_code(), 404);
    assert_eq!(r.get_reason_phrase(), PhpString::from(""));
}

/// A `StreamInterface` mock that fails when it is turned into a string.
struct NeverToString(PsrStream);

impl StreamInterface for NeverToString {
    fn to_php_string(&self) -> Result<PhpString, Thrown> {
        panic!("__toString() must not be called")
    }
    fn close(&self) -> Result<(), Thrown> {
        Ok(())
    }
    fn detach(&self) -> Option<Resource> {
        None
    }
    fn get_size(&self) -> Result<Option<i64>, Thrown> {
        Ok(None)
    }
    fn tell(&self) -> Result<i64, Thrown> {
        self.0.tell()
    }
    fn eof(&self) -> bool {
        true
    }
    fn is_seekable(&self) -> bool {
        false
    }
    fn seek(&self, offset: i64, whence: Whence) -> Result<(), Thrown> {
        self.0.seek(offset, whence)
    }
    fn is_writable(&self) -> bool {
        false
    }
    fn write(&self, string: &[u8]) -> Result<i64, Thrown> {
        self.0.write(string)
    }
    fn is_readable(&self) -> bool {
        false
    }
    fn read(&self, length: i64) -> Result<PhpString, Thrown> {
        self.0.read(length)
    }
    fn get_contents(&self) -> Result<PhpString, Thrown> {
        self.0.get_contents()
    }
    fn get_metadata(&self, _key: Option<&[u8]>) -> Value {
        Value::Null
    }
}

#[test]
fn test_constructor_does_not_read_stream_body() {
    let body: PsrStream = Arc::new(NeverToString(Stream::create("")));
    let r = Response::new(
        200,
        &PhpArray::new(),
        Some(Arc::clone(&body).into()),
        b"1.1",
        None,
    )
    .unwrap();
    assert!(Arc::ptr_eq(&body, &r.get_body()));
}

#[test]
fn test_status_can_be_numeric_string() {
    let r = with(404, &PhpArray::new());
    let r2 = r.with_status(201, b"").unwrap();
    assert_eq!(r.get_status_code(), 404);
    assert_eq!(r.get_reason_phrase(), PhpString::from("Not Found"));
    assert_eq!(r2.get_status_code(), 201);
    assert_eq!(r2.get_reason_phrase(), PhpString::from("Created"));
}

#[test]
fn test_can_construct_with_headers() {
    let r = with(200, &php_array!["Foo" => "Bar"]);
    assert_eq!(r.get_headers(), headers(&[("Foo", &["Bar"])]));
    assert_eq!(r.get_header_line(b"Foo"), PhpString::from("Bar"));
    assert_eq!(r.get_header(b"Foo"), strings(&["Bar"]));
}

#[test]
fn test_can_construct_with_headers_as_array() {
    let r = with(
        200,
        &php_array!["Foo" => Value::Array(PhpArray::list(["baz".into(), "bar".into()]))],
    );
    assert_eq!(r.get_headers(), headers(&[("Foo", &["baz", "bar"])]));
    assert_eq!(r.get_header_line(b"Foo"), PhpString::from("baz, bar"));
    assert_eq!(r.get_header(b"Foo"), strings(&["baz", "bar"]));
}

#[test]
fn test_can_construct_with_body() {
    let r = Response::new(200, &PhpArray::new(), Some("baz".into()), b"1.1", None).unwrap();
    assert_eq!(
        r.get_body().to_php_string().unwrap(),
        PhpString::from("baz")
    );
}

#[test]
fn test_null_body() {
    let r = Response::new(200, &PhpArray::new(), None, b"1.1", None).unwrap();
    assert_eq!(r.get_body().to_php_string().unwrap(), PhpString::from(""));
}

#[test]
fn test_falsey_body() {
    let r = Response::new(200, &PhpArray::new(), Some("0".into()), b"1.1", None).unwrap();
    assert_eq!(r.get_body().to_php_string().unwrap(), PhpString::from("0"));
}

#[test]
fn test_can_construct_with_reason() {
    let r = Response::new(200, &PhpArray::new(), None, b"1.1", Some(b"bar")).unwrap();
    assert_eq!(r.get_reason_phrase(), PhpString::from("bar"));
    let r = Response::new(200, &PhpArray::new(), None, b"1.1", Some(b"0")).unwrap();
    assert_eq!(
        r.get_reason_phrase(),
        PhpString::from("0"),
        "Falsey reason works"
    );
}

#[test]
fn test_can_construct_with_protocol_version() {
    let r = Response::new(200, &PhpArray::new(), None, b"1000", None).unwrap();
    assert_eq!(r.get_protocol_version(), PhpString::from("1000"));
}

#[test]
fn test_with_status_code_and_no_reason() {
    let r = new_response().with_status(201, b"").unwrap();
    assert_eq!(r.get_status_code(), 201);
    assert_eq!(r.get_reason_phrase(), PhpString::from("Created"));
}

#[test]
fn test_with_status_code_and_reason() {
    let r = new_response().with_status(201, b"Foo").unwrap();
    assert_eq!(r.get_status_code(), 201);
    assert_eq!(r.get_reason_phrase(), PhpString::from("Foo"));
    let r = new_response().with_status(201, b"0").unwrap();
    assert_eq!(r.get_status_code(), 201);
    assert_eq!(
        r.get_reason_phrase(),
        PhpString::from("0"),
        "Falsey reason works"
    );
}

#[test]
fn test_with_protocol_version() {
    let r = new_response().with_protocol_version(b"1000").unwrap();
    assert_eq!(r.get_protocol_version(), PhpString::from("1000"));
}

#[test]
fn test_same_instance_when_same_protocol() {
    let r = new_response();
    assert_same_response(&r, &r.with_protocol_version(b"1.1").unwrap());
}

#[test]
fn test_with_body() {
    let b = Psr17Factory.create_stream(b"0").unwrap();
    let r = new_response().with_body(b).unwrap();
    assert_eq!(r.get_body().to_php_string().unwrap(), PhpString::from("0"));
}

#[test]
fn test_same_instance_when_same_body() {
    let r = new_response();
    let b = r.get_body();
    assert_same_response(&r, &r.with_body(b).unwrap());
}

#[test]
fn test_with_header() {
    let r = with(200, &php_array!["Foo" => "Bar"]);
    let r2 = r.with_header(b"baZ", "Bam".into()).unwrap();
    assert_eq!(r.get_headers(), headers(&[("Foo", &["Bar"])]));
    assert_eq!(
        r2.get_headers(),
        headers(&[("Foo", &["Bar"]), ("baZ", &["Bam"])])
    );
    assert_eq!(r2.get_header_line(b"baz"), PhpString::from("Bam"));
    assert_eq!(r2.get_header(b"baz"), strings(&["Bam"]));
}

#[test]
fn test_with_header_as_array() {
    let r = with(200, &php_array!["Foo" => "Bar"]);
    let r2 = r
        .with_header(b"baZ", HeaderValue::Many(strings(&["Bam", "Bar"])))
        .unwrap();
    assert_eq!(r.get_headers(), headers(&[("Foo", &["Bar"])]));
    assert_eq!(
        r2.get_headers(),
        headers(&[("Foo", &["Bar"]), ("baZ", &["Bam", "Bar"])])
    );
    assert_eq!(r2.get_header_line(b"baz"), PhpString::from("Bam, Bar"));
    assert_eq!(r2.get_header(b"baz"), strings(&["Bam", "Bar"]));
}

#[test]
fn test_with_header_replaces_different_case() {
    let r = with(200, &php_array!["Foo" => "Bar"]);
    let r2 = r.with_header(b"foO", "Bam".into()).unwrap();
    assert_eq!(r.get_headers(), headers(&[("Foo", &["Bar"])]));
    assert_eq!(r2.get_headers(), headers(&[("foO", &["Bam"])]));
    assert_eq!(r2.get_header_line(b"foo"), PhpString::from("Bam"));
    assert_eq!(r2.get_header(b"foo"), strings(&["Bam"]));
}

#[test]
fn test_with_added_header() {
    let r = with(200, &php_array!["Foo" => "Bar"]);
    let r2 = r.with_added_header(b"foO", "Baz".into()).unwrap();
    assert_eq!(r.get_headers(), headers(&[("Foo", &["Bar"])]));
    assert_eq!(r2.get_headers(), headers(&[("Foo", &["Bar", "Baz"])]));
    assert_eq!(r2.get_header_line(b"foo"), PhpString::from("Bar, Baz"));
    assert_eq!(r2.get_header(b"foo"), strings(&["Bar", "Baz"]));
}

#[test]
fn test_with_added_header_as_array() {
    let r = with(200, &php_array!["Foo" => "Bar"]);
    let r2 = r
        .with_added_header(b"foO", HeaderValue::Many(strings(&["Baz", "Bam"])))
        .unwrap();
    assert_eq!(r.get_headers(), headers(&[("Foo", &["Bar"])]));
    assert_eq!(
        r2.get_headers(),
        headers(&[("Foo", &["Bar", "Baz", "Bam"])])
    );
    assert_eq!(r2.get_header_line(b"foo"), PhpString::from("Bar, Baz, Bam"));
    assert_eq!(r2.get_header(b"foo"), strings(&["Bar", "Baz", "Bam"]));
}

#[test]
fn test_with_added_header_that_does_not_exist() {
    let r = with(200, &php_array!["Foo" => "Bar"]);
    let r2 = r.with_added_header(b"nEw", "Baz".into()).unwrap();
    assert_eq!(r.get_headers(), headers(&[("Foo", &["Bar"])]));
    assert_eq!(
        r2.get_headers(),
        headers(&[("Foo", &["Bar"]), ("nEw", &["Baz"])])
    );
    assert_eq!(r2.get_header_line(b"new"), PhpString::from("Baz"));
    assert_eq!(r2.get_header(b"new"), strings(&["Baz"]));
}

#[test]
fn test_without_header_that_exists() {
    let r = with(200, &php_array!["Foo" => "Bar", "Baz" => "Bam"]);
    let r2 = r.without_header(b"foO");
    assert!(r.has_header(b"foo"));
    assert_eq!(
        r.get_headers(),
        headers(&[("Foo", &["Bar"]), ("Baz", &["Bam"])])
    );
    assert!(!r2.has_header(b"foo"));
    assert_eq!(r2.get_headers(), headers(&[("Baz", &["Bam"])]));
}

#[test]
fn test_without_header_that_does_not_exist() {
    let r = with(200, &php_array!["Baz" => "Bam"]);
    let r2 = r.without_header(b"foO");
    assert_same_response(&r, &r2);
    assert!(!r2.has_header(b"foo"));
    assert_eq!(r2.get_headers(), headers(&[("Baz", &["Bam"])]));
}

#[test]
fn test_same_instance_when_removing_missing_header() {
    let r = new_response();
    assert_same_response(&r, &r.without_header(b"foo"));
}

#[rstest]
#[case::constructor(with(200, &php_array!["OWS" => " \t \tFoo\t \t "]))]
#[case::with_header(new_response().with_header(b"OWS", " \t \tFoo\t \t ".into()).unwrap())]
#[case::with_added_header(
    new_response().with_added_header(b"OWS", " \t \tFoo\t \t ".into()).unwrap()
)]
fn test_header_values_are_trimmed(#[case] r: Response) {
    assert_eq!(
        (
            r.get_headers(),
            r.get_header_line(b"OWS"),
            r.get_header(b"OWS")
        ),
        (
            headers(&[("OWS", &["Foo"])]),
            PhpString::from("Foo"),
            strings(&["Foo"])
        )
    );
}

#[rstest]
#[case::empty_array_value(
    b"foo",
    Value::Array(PhpArray::new()),
    "Header values must be a string or an array of strings, empty array given"
)]
#[case::object_value(
    b"foo",
    StdClass::object(PhpArray::new()),
    "Header values must be RFC 7230 compatible strings"
)]
#[case::array_name(b"", "foo".into(), "Header name must be an RFC 7230 compatible string")]
#[case::false_name(b"", "foo".into(), "Header name must be an RFC 7230 compatible string")]
#[case::object_name(b"", "foo".into(), "Header name must be an RFC 7230 compatible string")]
#[case::empty_name(b"", "foo".into(), "Header name must be an RFC 7230 compatible string")]
#[case::crlf_crlf(
    b"Content-Type\r\n\r\n",
    "foo".into(),
    "Header name must be an RFC 7230 compatible string"
)]
#[case::crlf(b"Content-Type\r\n", "foo".into(), "Header name must be an RFC 7230 compatible string")]
#[case::lf(b"Content-Type\n", "foo".into(), "Header name must be an RFC 7230 compatible string")]
#[case::leading_crlf(
    b"\r\nContent-Type",
    "foo".into(),
    "Header name must be an RFC 7230 compatible string"
)]
#[case::leading_lf(b"\nContent-Type", "foo".into(), "Header name must be an RFC 7230 compatible string")]
#[case::only_lf(b"\n", "foo".into(), "Header name must be an RFC 7230 compatible string")]
#[case::only_crlf(b"\r\n", "foo".into(), "Header name must be an RFC 7230 compatible string")]
#[case::tab(b"\t", "foo".into(), "Header name must be an RFC 7230 compatible string")]
fn test_with_invalid_header(
    #[case] header: &[u8],
    #[case] header_value: Value,
    #[case] expected_message: &str,
) {
    let r = new_response();
    assert_thrown(
        r.try_with_header(header, &header_value),
        INVALID,
        expected_message,
    );
}
