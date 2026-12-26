//! Port of tests/UriTest.php.
//!
//! n/a: the tests that pass an array where a string is due
//! (testSchemeMustHaveCorrectType, testHostMustHaveCorrectType,
//! testPathMustHaveCorrectType, testQueryMustHaveCorrectType,
//! testFragmentMustHaveCorrectType): the Rust parameters are byte
//! strings. testPortPassedAsStringIsCastedToInt passes the port as the
//! integer PHP makes of `'8080'`.
//!
//! Upstream: nyholm/psr7 tests/UriTest.php

use std::sync::Arc;

use php2rs_compatibility_tools::value::PhpString;
use php2rs_nyholm_psr7::Uri;
use psr_http_message::Uri as PsrUri;
use rstest::rstest;

use crate::support::{assert_thrown, assert_throws};

const INVALID: &str = "InvalidArgumentException";

fn uri(s: &str) -> PsrUri {
    Uri::new(s.as_bytes()).unwrap()
}

fn empty() -> PsrUri {
    uri("")
}

fn s(value: &str) -> PhpString {
    PhpString::from(value)
}

/// The eight components of a URI and its string, for one comparison.
fn parts(uri: &PsrUri) -> [PhpString; 7] {
    [
        uri.get_scheme(),
        uri.get_authority(),
        uri.get_user_info(),
        uri.get_host(),
        uri.get_path(),
        uri.get_query(),
        uri.get_fragment(),
    ]
}

#[test]
fn test_parses_provided_uri() {
    let uri = uri("https://user:pass@example.com:8080/path/123?q=abc#test");
    assert_eq!(
        parts(&uri),
        [
            s("https"),
            s("user:pass@example.com:8080"),
            s("user:pass"),
            s("example.com"),
            s("/path/123"),
            s("q=abc"),
            s("test"),
        ]
    );
    assert_eq!(uri.get_port(), Some(8080));
    assert_eq!(
        uri.to_php_string(),
        s("https://user:pass@example.com:8080/path/123?q=abc#test")
    );
}

#[test]
fn test_can_transform_and_retrieve_parts_individually() {
    let uri = empty()
        .with_scheme(b"https")
        .unwrap()
        .with_user_info(b"user", Some(b"pass"))
        .unwrap()
        .with_host(b"example.com")
        .unwrap()
        .with_port(Some(8080))
        .unwrap()
        .with_path(b"/path/123")
        .unwrap()
        .with_query(b"q=abc")
        .unwrap()
        .with_fragment(b"test");
    assert_eq!(
        parts(&uri),
        [
            s("https"),
            s("user:pass@example.com:8080"),
            s("user:pass"),
            s("example.com"),
            s("/path/123"),
            s("q=abc"),
            s("test"),
        ]
    );
    assert_eq!(uri.get_port(), Some(8080));
    assert_eq!(
        uri.to_php_string(),
        s("https://user:pass@example.com:8080/path/123?q=abc#test")
    );
}

#[test]
fn test_supports_url_encoded_values() {
    let uri = empty()
        .with_scheme(b"https")
        .unwrap()
        .with_user_info(b"foo\\user%3D=", Some(b"pass%3D="))
        .unwrap()
        .with_host(b"example.com")
        .unwrap()
        .with_port(Some(8080))
        .unwrap()
        .with_path(b"/path/123")
        .unwrap()
        .with_query(b"q=abc")
        .unwrap()
        .with_fragment(b"test");
    assert_eq!(
        parts(&uri),
        [
            s("https"),
            s("foo\\user%3D%3D:pass%3D%3D@example.com:8080"),
            s("foo\\user%3D%3D:pass%3D%3D"),
            s("example.com"),
            s("/path/123"),
            s("q=abc"),
            s("test"),
        ]
    );
    assert_eq!(uri.get_port(), Some(8080));
    assert_eq!(
        uri.to_php_string(),
        s("https://foo\\user%3D%3D:pass%3D%3D@example.com:8080/path/123?q=abc#test")
    );
}

#[rstest]
#[case::path_rootless("urn:path-rootless")]
#[case::path_with_colon("urn:path:with:colon")]
#[case::path_absolute("urn:/path-absolute")]
#[case::scheme_and_slash("urn:/")]
#[case::only_scheme("urn:")]
#[case::only_slash("/")]
#[case::relative("relative/")]
#[case::zero("0")]
#[case::empty("")]
#[case::network_path("//example.org")]
#[case::network_path_slash("//example.org/")]
#[case::network_path_query_fragment("//example.org?q#h")]
#[case::only_query("?q")]
#[case::only_query_pairs("?q=abc&foo=bar")]
#[case::only_fragment("#fragment")]
#[case::dot_segments("./foo/../bar")]
fn test_valid_uris_stay_valid(#[case] input: &str) {
    assert_eq!(uri(input).to_php_string(), s(input));
}

#[rstest]
#[case::no_host("http://")]
#[case::host_with_colon("urn://host:with:colon")]
fn test_invalid_uris_throw_exception(#[case] invalid_uri: &str) {
    let error = Uri::new(invalid_uri.as_bytes()).err().unwrap();
    assert!(error.class == INVALID && error.message.as_bytes().starts_with(b"Unable to parse URI"));
}

#[test]
fn test_port_must_be_valid() {
    assert_thrown(
        empty().with_port(Some(100_000)),
        INVALID,
        "Invalid port: 100000. Must be between 0 and 65535",
    );
}

#[test]
fn test_with_port_cannot_be_negative() {
    assert_thrown(
        empty().with_port(Some(-1)),
        INVALID,
        "Invalid port: -1. Must be between 0 and 65535",
    );
}

#[test]
fn test_parse_uri_port_cannot_be_negative() {
    assert_thrown(
        Uri::new(b"//example.com:-1"),
        INVALID,
        "Unable to parse URI: \"//example.com:-1\"",
    );
}

#[test]
fn test_parse_uri_port_can_be_zero() {
    assert_eq!(uri("//example.com:0").get_port(), Some(0));
}

#[rstest]
#[case::crlf_header(b"example.com\r\nX: y")]
#[case::lf(b"example.com\n")]
#[case::nul(b"example.com\x00")]
#[case::unit_separator(b"example.com\x1f")]
#[case::del(b"example.com\x7f")]
fn test_host_rejects_control_characters(#[case] host: &[u8]) {
    assert_throws(empty().with_host(host), INVALID);
}

#[test]
fn test_can_parse_falsey_uri_parts() {
    let uri = uri("0://0:0@0/0?0#0");
    assert_eq!(
        parts(&uri),
        [
            s("0"),
            s("0:0@0"),
            s("0:0"),
            s("0"),
            s("/0"),
            s("0"),
            s("0")
        ]
    );
    assert_eq!(uri.to_php_string(), s("0://0:0@0/0?0#0"));
}

#[test]
fn test_can_construct_falsey_uri_parts() {
    let uri = empty()
        .with_scheme(b"0")
        .unwrap()
        .with_user_info(b"0", Some(b"0"))
        .unwrap()
        .with_host(b"0")
        .unwrap()
        .with_path(b"/0")
        .unwrap()
        .with_query(b"0")
        .unwrap()
        .with_fragment(b"0");
    assert_eq!(
        parts(&uri),
        [
            s("0"),
            s("0:0@0"),
            s("0:0"),
            s("0"),
            s("/0"),
            s("0"),
            s("0")
        ]
    );
    assert_eq!(uri.to_php_string(), s("0://0:0@0/0?0#0"));
}

#[test]
fn test_scheme_is_normalized_to_lowercase() {
    let u = uri("HTTP://example.com");
    assert_eq!(u.get_scheme(), s("http"));
    assert_eq!(u.to_php_string(), s("http://example.com"));
    let u = uri("//example.com").with_scheme(b"HTTP").unwrap();
    assert_eq!(u.get_scheme(), s("http"));
    assert_eq!(u.to_php_string(), s("http://example.com"));
}

#[test]
fn test_host_is_normalized_to_lowercase() {
    let u = uri("//eXaMpLe.CoM");
    assert_eq!(u.get_host(), s("example.com"));
    assert_eq!(u.to_php_string(), s("//example.com"));
    let u = empty().with_host(b"eXaMpLe.CoM").unwrap();
    assert_eq!(u.get_host(), s("example.com"));
    assert_eq!(u.to_php_string(), s("//example.com"));
}

#[test]
fn test_port_is_null_if_standard_port_for_scheme() {
    // HTTPS standard port
    let u = uri("https://example.com:443");
    assert_eq!(u.get_port(), None);
    assert_eq!(u.get_authority(), s("example.com"));
    let u = uri("https://example.com").with_port(Some(443)).unwrap();
    assert_eq!(u.get_port(), None);
    assert_eq!(u.get_authority(), s("example.com"));
    // HTTP standard port
    let u = uri("http://example.com:80");
    assert_eq!(u.get_port(), None);
    assert_eq!(u.get_authority(), s("example.com"));
    let u = uri("http://example.com").with_port(Some(80)).unwrap();
    assert_eq!(u.get_port(), None);
    assert_eq!(u.get_authority(), s("example.com"));
}

#[test]
fn test_port_is_returned_if_scheme_unknown() {
    let u = uri("//example.com").with_port(Some(80)).unwrap();
    assert_eq!(u.get_port(), Some(80));
    assert_eq!(u.get_authority(), s("example.com:80"));
}

#[test]
fn test_standard_port_is_null_if_scheme_changes() {
    let u = uri("http://example.com:443");
    assert_eq!(u.get_scheme(), s("http"));
    assert_eq!(u.get_port(), Some(443));
    let u = u.with_scheme(b"https").unwrap();
    assert_eq!(u.get_port(), None);
}

#[test]
fn test_port_passed_as_string_is_casted_to_int() {
    let u = uri("//example.com").with_port(Some(8080)).unwrap();
    assert_eq!(u.get_port(), Some(8080), "Port is returned as integer");
    assert_eq!(u.get_authority(), s("example.com:8080"));
}

#[test]
fn test_port_can_be_removed() {
    let u = uri("http://example.com:8080").with_port(None).unwrap();
    assert_eq!(u.get_port(), None);
    assert_eq!(u.to_php_string(), s("http://example.com"));
}

#[test]
fn test_authority_with_user_info_but_without_host() {
    let u = empty().with_user_info(b"user", Some(b"pass")).unwrap();
    assert_eq!(u.get_user_info(), s("user:pass"));
    assert_eq!(u.get_authority(), s(""));
}

#[rstest]
#[case::spaces(
    "/pa th?q=va lue#frag ment",
    "/pa%20th",
    "q=va%20lue",
    "frag%20ment",
    "/pa%20th?q=va%20lue#frag%20ment"
)]
#[case::multibyte(
    "/€?€#€",
    "/%E2%82%AC",
    "%E2%82%AC",
    "%E2%82%AC",
    "/%E2%82%AC?%E2%82%AC#%E2%82%AC"
)]
#[case::already_encoded(
    "/pa%20th?q=va%20lue#frag%20ment",
    "/pa%20th",
    "q=va%20lue",
    "frag%20ment",
    "/pa%20th?q=va%20lue#frag%20ment"
)]
#[case::invalid_percent_encoding(
    "/pa%2-th?q=va%2-lue#frag%2-ment",
    "/pa%252-th",
    "q=va%252-lue",
    "frag%252-ment",
    "/pa%252-th?q=va%252-lue#frag%252-ment"
)]
#[case::path_segments(
    "/pa/th//two?q=va/lue#frag/ment",
    "/pa/th//two",
    "q=va/lue",
    "frag/ment",
    "/pa/th//two?q=va/lue#frag/ment"
)]
#[case::unreserved_and_sub_delims(
    "/a-zA-Z0-9.-_~!$&'()*+,;=:@?a-zA-Z0-9.-_~!$&'()*+,;=:@#a-zA-Z0-9.-_~!$&'()*+,;=:@",
    "/a-zA-Z0-9.-_~!$&'()*+,;=:@",
    "a-zA-Z0-9.-_~!$&'()*+,;=:@",
    "a-zA-Z0-9.-_~!$&'()*+,;=:@",
    "/a-zA-Z0-9.-_~!$&'()*+,;=:@?a-zA-Z0-9.-_~!$&'()*+,;=:@#a-zA-Z0-9.-_~!$&'()*+,;=:@"
)]
#[case::encoded_unreserved(
    "/p%61th?q=v%61lue#fr%61gment",
    "/p%61th",
    "q=v%61lue",
    "fr%61gment",
    "/p%61th?q=v%61lue#fr%61gment"
)]
fn test_uri_components_get_encoded_properly(
    #[case] input: &str,
    #[case] path: &str,
    #[case] query: &str,
    #[case] fragment: &str,
    #[case] output: &str,
) {
    let uri = uri(input);
    assert_eq!(
        [
            uri.get_path(),
            uri.get_query(),
            uri.get_fragment(),
            uri.to_php_string()
        ],
        [s(path), s(query), s(fragment), s(output)]
    );
}

#[test]
fn test_with_path_encodes_properly() {
    let uri = empty().with_path("/baz?#€/b%61r".as_bytes()).unwrap();
    // Query and fragment delimiters and multibyte chars are encoded.
    assert_eq!(uri.get_path(), s("/baz%3F%23%E2%82%AC/b%61r"));
    assert_eq!(uri.to_php_string(), s("/baz%3F%23%E2%82%AC/b%61r"));
}

#[test]
fn test_with_query_encodes_properly() {
    let uri = empty().with_query("?=#&€=/&b%61r".as_bytes()).unwrap();
    assert_eq!(uri.get_query(), s("?=%23&%E2%82%AC=/&b%61r"));
    assert_eq!(uri.to_php_string(), s("??=%23&%E2%82%AC=/&b%61r"));
}

#[test]
fn test_with_fragment_encodes_properly() {
    let uri = empty().with_fragment("#€?/b%61r".as_bytes());
    assert_eq!(uri.get_fragment(), s("%23%E2%82%AC?/b%61r"));
    assert_eq!(uri.to_php_string(), s("#%23%E2%82%AC?/b%61r"));
}

#[test]
fn test_allows_for_relative_uri() {
    let uri = empty().with_path(b"foo").unwrap();
    assert_eq!(uri.get_path(), s("foo"));
    assert_eq!(uri.to_php_string(), s("foo"));
}

#[test]
fn test_adds_slash_for_relative_uri_string_with_host() {
    let uri = empty()
        .with_path(b"foo")
        .unwrap()
        .with_host(b"example.com")
        .unwrap();
    assert_eq!(uri.get_path(), s("/foo"));
    assert_eq!(uri.to_php_string(), s("//example.com/foo"));
}

#[test]
fn test_remove_extra_slashes_wihout_host() {
    let uri = empty().with_path(b"//foo").unwrap();
    assert_eq!(uri.get_path(), s("/foo"));
    assert_eq!(uri.to_php_string(), s("/foo"));
}

#[test]
fn test_default_return_values_of_getters() {
    let uri = empty();
    assert_eq!(
        parts(&uri),
        [s(""), s(""), s(""), s(""), s(""), s(""), s("")]
    );
    assert_eq!(uri.get_port(), None);
}

#[test]
fn test_immutability() {
    let uri = empty();
    let not_same = |other: &PsrUri| !Arc::ptr_eq(&uri, other);
    assert!(not_same(&uri.with_scheme(b"https").unwrap()));
    assert!(not_same(
        &uri.with_user_info(b"user", Some(b"pass")).unwrap()
    ));
    assert!(not_same(&uri.with_host(b"example.com").unwrap()));
    assert!(not_same(&uri.with_port(Some(8080)).unwrap()));
    assert!(not_same(&uri.with_path(b"/path/123").unwrap()));
    assert!(not_same(&uri.with_query(b"q=abc").unwrap()));
    assert!(not_same(&uri.with_fragment(b"test")));
}

#[test]
fn test_utf8_host() {
    let u = uri("http://ουτοπία.δπθ.gr/");
    assert_eq!(u.get_host(), s("ουτοπία.δπθ.gr"));
    let new = u.with_host("程式设计.com".as_bytes()).unwrap();
    assert_eq!(new.get_host(), s("程式设计.com"));
    let test_domain = "παράδειγμα.δοκιμή";
    let u = empty().with_host(test_domain.as_bytes()).unwrap();
    assert_eq!(u.get_host(), s(test_domain));
    assert_eq!(u.to_php_string(), s(&format!("//{test_domain}")));
}
