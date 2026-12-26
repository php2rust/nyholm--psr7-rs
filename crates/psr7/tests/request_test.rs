//! Port of tests/RequestTest.php.
//!
//! `assertSame($r1, $r2)` on requests: a request is a value here; "the
//! same instance" is a request with the same state and the same URI and
//! body handles ([`assert_same_request`]). `createMock(UriInterface)` is
//! [`HostMock`], a URI whose host is given.
//!
//! Upstream: nyholm/psr7 tests/RequestTest.php

use std::sync::Arc;

use php2rs_compatibility_tools::value::{PhpArray, PhpString, Thrown, Value, php_array};
use php2rs_nyholm_psr7::{Request, Stream, Uri};
use psr_http_factory::UriArg;
use psr_http_message::{Headers, MessageInterface, RequestInterface, Uri as PsrUri, UriInterface};
use rstest::rstest;

use crate::support::{assert_thrown, assert_throws};

const INVALID: &str = "InvalidArgumentException";

fn request(method: &str, uri: &str) -> Request {
    Request::create(method.as_bytes(), uri).unwrap()
}

fn request_with(method: &str, uri: &str, headers: &PhpArray) -> Request {
    Request::new(method.as_bytes(), uri.into(), headers, None, b"1.1").unwrap()
}

fn uri(s: &str) -> PsrUri {
    Uri::new(s.as_bytes()).unwrap()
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

/// `assertSame($a, $b)` for two requests.
#[track_caller]
fn assert_same_request(a: &Request, b: &Request) {
    assert!(Arc::ptr_eq(&a.get_uri(), &b.get_uri()));
    assert!(Arc::ptr_eq(&a.get_body(), &b.get_body()));
    assert_eq!(
        (
            a.get_method(),
            a.get_request_target(),
            a.get_protocol_version(),
            a.get_headers(),
        ),
        (
            b.get_method(),
            b.get_request_target(),
            b.get_protocol_version(),
            b.get_headers(),
        )
    );
}

/// `createMock(UriInterface::class)` with `getHost()` stubbed: the other
/// methods give PHPUnit's defaults (`''`, `null`, the mock itself).
struct HostMock {
    host: &'static [u8],
}

impl HostMock {
    fn shared(host: &'static [u8]) -> PsrUri {
        Arc::new(Self { host })
    }
}

impl UriInterface for HostMock {
    fn get_scheme(&self) -> PhpString {
        PhpString::default()
    }
    fn get_authority(&self) -> PhpString {
        PhpString::default()
    }
    fn get_user_info(&self) -> PhpString {
        PhpString::default()
    }
    fn get_host(&self) -> PhpString {
        self.host.into()
    }
    fn get_port(&self) -> Option<i64> {
        None
    }
    fn get_path(&self) -> PhpString {
        PhpString::default()
    }
    fn get_query(&self) -> PhpString {
        PhpString::default()
    }
    fn get_fragment(&self) -> PhpString {
        PhpString::default()
    }
    fn with_scheme(&self, _scheme: &[u8]) -> Result<PsrUri, Thrown> {
        Ok(Self::shared(self.host))
    }
    fn with_user_info(&self, _user: &[u8], _password: Option<&[u8]>) -> Result<PsrUri, Thrown> {
        Ok(Self::shared(self.host))
    }
    fn with_host(&self, _host: &[u8]) -> Result<PsrUri, Thrown> {
        Ok(Self::shared(self.host))
    }
    fn with_port(&self, _port: Option<i64>) -> Result<PsrUri, Thrown> {
        Ok(Self::shared(self.host))
    }
    fn with_path(&self, _path: &[u8]) -> Result<PsrUri, Thrown> {
        Ok(Self::shared(self.host))
    }
    fn with_query(&self, _query: &[u8]) -> Result<PsrUri, Thrown> {
        Ok(Self::shared(self.host))
    }
    fn with_fragment(&self, _fragment: &[u8]) -> PsrUri {
        Self::shared(self.host)
    }
    fn to_php_string(&self) -> PhpString {
        PhpString::default()
    }
}

#[test]
fn test_request_uri_may_be_string() {
    let r = request("GET", "/");
    assert_eq!(r.get_uri().to_php_string(), PhpString::from("/"));
}

#[test]
fn test_request_uri_may_be_uri() {
    let uri = uri("/");
    let r = Request::create(b"GET", Arc::clone(&uri)).unwrap();
    assert!(Arc::ptr_eq(&uri, &r.get_uri()));
}

#[test]
fn test_validate_request_uri() {
    assert_thrown(
        Request::create(b"GET", "///"),
        INVALID,
        "Unable to parse URI: \"///\"",
    );
}

#[test]
fn test_can_construct_with_body() {
    let r = Request::new(
        b"GET",
        "/".into(),
        &PhpArray::new(),
        Some("baz".into()),
        b"1.1",
    )
    .unwrap();
    assert_eq!(
        r.get_body().to_php_string().unwrap(),
        PhpString::from("baz")
    );
}

#[test]
fn test_null_body() {
    let r = Request::new(b"GET", "/".into(), &PhpArray::new(), None, b"1.1").unwrap();
    assert_eq!(r.get_body().to_php_string().unwrap(), PhpString::from(""));
}

#[test]
fn test_falsey_body() {
    let r = Request::new(
        b"GET",
        "/".into(),
        &PhpArray::new(),
        Some("0".into()),
        b"1.1",
    )
    .unwrap();
    assert_eq!(r.get_body().to_php_string().unwrap(), PhpString::from("0"));
}

#[test]
fn test_constructor_does_not_read_stream_body() {
    // The body is never turned into a string: a stream given as the body
    // is kept as it is.
    let body = Stream::create("");
    let r = Request::new(
        b"GET",
        "/".into(),
        &PhpArray::new(),
        Some(Arc::clone(&body).into()),
        b"1.1",
    )
    .unwrap();
    assert!(Arc::ptr_eq(&body, &r.get_body()));
}

#[test]
fn test_with_uri() {
    let r1 = request("GET", "/");
    let u1 = r1.get_uri();
    let u2 = uri("http://www.example.com");
    let r2 = r1.with_uri(Arc::clone(&u2), false).unwrap();
    assert!(!Arc::ptr_eq(&r1.get_uri(), &r2.get_uri()));
    assert!(Arc::ptr_eq(&u2, &r2.get_uri()));
    assert!(Arc::ptr_eq(&u1, &r1.get_uri()));

    let r3 = request("GET", "/");
    let u3 = r3.get_uri();
    let r4 = r3.with_uri(u3, false).unwrap();
    assert_same_request(&r3, &r4);

    let u4 = uri("/");
    let r5 = r3.with_uri(u4, false).unwrap();
    assert!(!Arc::ptr_eq(&r3.get_uri(), &r5.get_uri()));
}

#[test]
fn test_same_instance_when_same_uri() {
    let r1 = request("GET", "http://foo.com");
    let r2 = r1.with_uri(r1.get_uri(), false).unwrap();
    assert_same_request(&r1, &r2);
}

#[test]
fn test_with_request_target() {
    let r1 = request("GET", "/");
    let r2 = r1.with_request_target(b"*").unwrap();
    assert_eq!(r2.get_request_target(), PhpString::from("*"));
    assert_eq!(r1.get_request_target(), PhpString::from("/"));
}

#[test]
fn test_with_invalid_request_target() {
    let r = request("GET", "/");
    assert_throws(r.with_request_target(b"foo bar"), INVALID);
}

#[test]
fn test_get_request_target() {
    let r = request("GET", "https://nyholm.tech");
    assert_eq!(r.get_request_target(), PhpString::from("/"));
    let r = request("GET", "https://nyholm.tech/foo?bar=baz");
    assert_eq!(r.get_request_target(), PhpString::from("/foo?bar=baz"));
    let r = request("GET", "https://nyholm.tech?bar=baz");
    assert_eq!(r.get_request_target(), PhpString::from("/?bar=baz"));
}

#[test]
fn test_request_target_does_not_allow_spaces() {
    let r1 = request("GET", "/");
    assert_thrown(
        r1.with_request_target(b"/foo bar"),
        INVALID,
        "Invalid request target provided; cannot contain whitespace",
    );
}

#[test]
fn test_request_target_defaults_to_slash() {
    let r1 = request("GET", "");
    assert_eq!(r1.get_request_target(), PhpString::from("/"));
    let r2 = request("GET", "*");
    assert_eq!(r2.get_request_target(), PhpString::from("*"));
    let r3 = request("GET", "http://foo.com/bar baz/");
    assert_eq!(r3.get_request_target(), PhpString::from("/bar%20baz/"));
}

#[test]
fn test_builds_request_target() {
    let r1 = request("GET", "http://foo.com/baz?bar=bam");
    assert_eq!(r1.get_request_target(), PhpString::from("/baz?bar=bam"));
}

#[test]
fn test_builds_request_target_with_falsey_query() {
    let r1 = request("GET", "http://foo.com/baz?0");
    assert_eq!(r1.get_request_target(), PhpString::from("/baz?0"));
}

#[test]
fn test_host_is_added_first() {
    let r = request_with(
        "GET",
        "http://foo.com/baz?bar=bam",
        &php_array!["Foo" => "Bar"],
    );
    assert_eq!(
        r.get_headers(),
        headers(&[("Host", &["foo.com"]), ("Foo", &["Bar"])])
    );
}

#[test]
fn test_can_get_header_as_csv() {
    let r = request_with(
        "GET",
        "http://foo.com/baz?bar=bam",
        &php_array!["Foo" => Value::Array(PhpArray::list(["a".into(), "b".into(), "c".into()]))],
    );
    assert_eq!(r.get_header_line(b"Foo"), PhpString::from("a, b, c"));
    assert_eq!(r.get_header_line(b"Bar"), PhpString::from(""));
}

#[test]
fn test_host_is_not_overwritten_when_preserving_host() {
    let r = request_with(
        "GET",
        "http://foo.com/baz?bar=bam",
        &php_array!["Host" => "a.com"],
    );
    assert_eq!(r.get_headers(), headers(&[("Host", &["a.com"])]));
    let r2 = r.with_uri(uri("http://www.foo.com/bar"), true).unwrap();
    assert_eq!(r2.get_header_line(b"Host"), PhpString::from("a.com"));
}

#[test]
fn test_overrides_host_with_uri() {
    let r = request("GET", "http://foo.com/baz?bar=bam");
    assert_eq!(r.get_headers(), headers(&[("Host", &["foo.com"])]));
    let r2 = r.with_uri(uri("http://www.baz.com/bar"), false).unwrap();
    assert_eq!(r2.get_header_line(b"Host"), PhpString::from("www.baz.com"));
}

#[test]
fn test_aggregates_headers() {
    let r = request_with(
        "GET",
        "",
        &php_array![
            "ZOO" => "zoobar",
            "zoo" => Value::Array(PhpArray::list(["foobar".into(), "zoobar".into()])),
        ],
    );
    assert_eq!(
        r.get_headers(),
        headers(&[("ZOO", &["zoobar", "foobar", "zoobar"])])
    );
    assert_eq!(
        r.get_header_line(b"zoo"),
        PhpString::from("zoobar, foobar, zoobar")
    );
}

#[test]
fn test_support_numeric_headers() {
    let r = request_with("GET", "", &php_array!["Content-Length" => 200]);
    assert_eq!(r.get_headers(), headers(&[("Content-Length", &["200"])]));
    assert_eq!(r.get_header_line(b"Content-Length"), PhpString::from("200"));
}

#[test]
fn test_support_numeric_header_names() {
    let r = request_with(
        "GET",
        "",
        &php_array!["200" => "NumericHeaderValue", "0" => "NumericHeaderValueZero"],
    );
    assert_eq!(
        r.get_headers(),
        headers(&[
            ("200", &["NumericHeaderValue"]),
            ("0", &["NumericHeaderValueZero"])
        ])
    );
    assert_eq!(r.get_header(b"200"), strings(&["NumericHeaderValue"]));
    assert_eq!(
        r.get_header_line(b"200"),
        PhpString::from("NumericHeaderValue")
    );
    assert_eq!(r.get_header(b"0"), strings(&["NumericHeaderValueZero"]));
    assert_eq!(
        r.get_header_line(b"0"),
        PhpString::from("NumericHeaderValueZero")
    );

    let r = r
        .with_header(b"300", "NumericHeaderValue2".into())
        .unwrap()
        .with_added_header(b"200", ["A", "B"].into())
        .unwrap();
    assert_eq!(
        r.get_headers(),
        headers(&[
            ("200", &["NumericHeaderValue", "A", "B"]),
            ("0", &["NumericHeaderValueZero"]),
            ("300", &["NumericHeaderValue2"]),
        ])
    );

    let r = r.without_header(b"300");
    assert_eq!(
        r.get_headers(),
        headers(&[
            ("200", &["NumericHeaderValue", "A", "B"]),
            ("0", &["NumericHeaderValueZero"]),
        ])
    );
}

#[test]
fn test_adds_port_to_header() {
    let r = request("GET", "http://foo.com:8124/bar");
    assert_eq!(r.get_header_line(b"host"), PhpString::from("foo.com:8124"));
}

#[test]
fn test_adds_port_to_header_and_replace_previous_port() {
    let r = request("GET", "http://foo.com:8124/bar");
    let r = r.with_uri(uri("http://foo.com:8125/bar"), false).unwrap();
    assert_eq!(r.get_header_line(b"host"), PhpString::from("foo.com:8125"));
}

#[test]
fn test_cannot_have_header_with_empty_name() {
    let r = request("GET", "https://example.com/");
    assert_thrown(
        r.with_header(b"", "Bar".into()),
        INVALID,
        "Header name must be an RFC 7230 compatible string",
    );
}

#[test]
fn test_can_have_header_with_empty_value() {
    let r = request("GET", "https://example.com/");
    let r = r.with_header(b"Foo", "".into()).unwrap();
    assert_eq!(r.get_header(b"Foo"), strings(&[""]));
}

#[test]
fn test_update_host_from_uri() {
    let request_ = request("GET", "/");
    let request_ = request_.with_uri(uri("https://nyholm.tech"), false);
    assert_eq!(
        request_.unwrap().get_header_line(b"Host"),
        PhpString::from("nyholm.tech")
    );

    let request_ = request("GET", "https://example.com/");
    assert_eq!(
        request_.get_header_line(b"Host"),
        PhpString::from("example.com")
    );
    let request_ = request_.with_uri(uri("https://nyholm.tech"), false);
    assert_eq!(
        request_.unwrap().get_header_line(b"Host"),
        PhpString::from("nyholm.tech")
    );

    let request_ = request("GET", "/");
    let request_ = request_
        .with_uri(uri("https://nyholm.tech:8080"), false)
        .unwrap();
    assert_eq!(
        request_.get_header_line(b"Host"),
        PhpString::from("nyholm.tech:8080")
    );

    let request_ = request("GET", "/");
    let request_ = request_
        .with_uri(uri("https://nyholm.tech:443"), false)
        .unwrap();
    assert_eq!(
        request_.get_header_line(b"Host"),
        PhpString::from("nyholm.tech")
    );
}

/// `provideHeaderValuesContainingNotAllowedChars()`.
fn header_values_containing_not_allowed_chars() -> Vec<Vec<u8>> {
    let mut tests: Vec<Vec<u8>> = [
        &b"new\nline"[..],
        b"new\r\nline",
        b"new\rline",
        b"new\r\n line",
        b"newline\n",
        b"\nnewline",
        b"newline\r\n",
        b"\n\rnewline",
    ]
    .iter()
    .map(|s| s.to_vec())
    .collect();
    for i in 0..=0xffu8 {
        if i == b'\t' || i == b' ' || (0x21..=0x7e).contains(&i) || i >= 0x80 {
            continue;
        }
        tests.push([b"foo".as_slice(), &[i], b"bar"].concat());
        tests.push([b"foo".as_slice(), &[i]].concat());
    }
    tests
}

#[test]
fn test_cannot_have_header_with_invalid_value() {
    let r = request("GET", "https://example.com/");
    for value in header_values_containing_not_allowed_chars() {
        assert_thrown(
            r.try_with_header(b"X-Test", &Value::String(value.as_slice().into())),
            INVALID,
            "Header values must be RFC 7230 compatible strings",
        );
    }
}

#[test]
fn test_cannot_have_header_with_invalid_name() {
    for name in header_values_containing_not_allowed_chars() {
        assert_throws(
            request("GET", "/").with_header(&name, "Bar".into()),
            INVALID,
        );
    }
}

#[rstest]
#[case::empty("")]
#[case::two_methods("GET POST")]
#[case::crlf_header("GET\r\nX: y")]
#[case::lf("GET\n")]
#[case::nul("GET\x00")]
fn test_constructor_rejects_invalid_method(#[case] method: &str) {
    assert_throws(Request::create(method.as_bytes(), "/"), INVALID);
}

#[rstest]
#[case::empty("")]
#[case::two_methods("GET POST")]
#[case::crlf_header("GET\r\nX: y")]
#[case::lf("GET\n")]
#[case::nul("GET\x00")]
fn test_with_method_rejects_invalid_method(#[case] method: &str) {
    assert_throws(request("GET", "/").with_method(method.as_bytes()), INVALID);
}

#[rstest]
#[case::get("GET")]
#[case::post("POST")]
#[case::m_search("M-SEARCH")]
#[case::all_token_chars("!#$%&'*+.^_`|~09Az-")]
fn test_valid_methods(#[case] method: &str) {
    assert_eq!(
        (
            request(method, "/").get_method(),
            request("GET", "/")
                .with_method(method.as_bytes())
                .unwrap()
                .get_method(),
        ),
        (PhpString::from(method), PhpString::from(method))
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
        Request::new(
            b"GET",
            "/".into(),
            &PhpArray::new(),
            None,
            version.as_bytes(),
        ),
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
        request("GET", "/").with_protocol_version(version.as_bytes()),
        INVALID,
    );
}

#[test]
fn test_constructor_rejects_invalid_uri_host() {
    let uri = HostMock::shared(b"example.com\r\nX: y");
    assert_throws(Request::create(b"GET", UriArg::Uri(uri)), INVALID);
}

#[test]
fn test_with_uri_rejects_invalid_host() {
    let uri = HostMock::shared(b"example.com\n");
    assert_throws(request("GET", "/").with_uri(uri, false), INVALID);
}

#[test]
fn test_uri_host_with_ipv6_and_port() {
    let uri = Uri::new(b"")
        .unwrap()
        .with_host(b"[::1]")
        .unwrap()
        .with_port(Some(8080))
        .unwrap();
    assert_eq!(
        Request::create(b"GET", uri)
            .unwrap()
            .get_header_line(b"Host"),
        PhpString::from("[::1]:8080")
    );
}
