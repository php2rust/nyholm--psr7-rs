//! Port of tests/StreamTest.php.
//!
//! n/a: testConstructorSeekWithStringContent (a string of 200000 bytes or
//! more goes into upstream's `Nyholm-Psr7-Zval://` user stream wrapper,
//! whose URI the test checks; php-value has no user stream wrappers) and
//! testUnseekableStreamWrapper (a user stream wrapper).
//!
//! testCanDetachStream: upstream's `$throws` helper catches the
//! `AssertionFailedError` of its own `$this->fail()`, so it checks
//! nothing for `eof()` and `getSize()`, which do not throw on a detached
//! stream; here those two give what upstream gives (`true`, `null`).
//!
//! Upstream: nyholm/psr7 tests/StreamTest.php

use std::fs;

use nyholm_psr7::Stream;
use php_value::stream::{self, Resource};
use php_value::{PhpString, Value};
use psr_http_message::{StreamInterface, Whence};

fn fopen(filename: &str, mode: &str) -> Resource {
    stream::fopen(filename.as_bytes(), mode.as_bytes())
        .unwrap()
        .unwrap()
}

#[test]
fn test_constructor_initializes_properties() {
    let handle = fopen("php://temp", "r+");
    stream::fwrite(&handle, b"data").unwrap();
    let stream = Stream::create(handle);
    assert!(stream.is_readable());
    assert!(stream.is_writable());
    assert!(stream.is_seekable());
    assert_eq!(
        stream.get_metadata(Some(b"uri")),
        Value::String("php://temp".into())
    );
    assert!(matches!(stream.get_metadata(None), Value::Array(_)));
    assert_eq!(stream.get_size().unwrap(), Some(4));
    assert!(!stream.eof());
    stream.close().unwrap();
}

#[test]
fn test_stream_closes_handle_on_destruct() {
    let handle = fopen("php://temp", "r");
    let stream = Stream::create(handle.clone());
    drop(stream);
    assert!(!handle.is_open());
}

#[test]
fn test_converts_to_string() {
    let handle = fopen("php://temp", "w+");
    stream::fwrite(&handle, b"data").unwrap();
    let stream = Stream::create(handle);
    assert_eq!(stream.to_php_string(), PhpString::from("data"));
    assert_eq!(stream.to_php_string(), PhpString::from("data"));
    stream.close().unwrap();
}

#[test]
fn test_build_from_string() {
    let stream = Stream::create("data");
    assert_eq!(stream.get_contents().unwrap(), PhpString::from("data"));
    assert_eq!(stream.to_php_string(), PhpString::from("data"));
    stream.close().unwrap();
}

#[test]
fn test_gets_contents() {
    let handle = fopen("php://temp", "w+");
    stream::fwrite(&handle, b"data").unwrap();
    let stream = Stream::create(handle);
    assert_eq!(stream.get_contents().unwrap(), PhpString::from(""));
    stream.seek(0, Whence::Set).unwrap();
    assert_eq!(stream.get_contents().unwrap(), PhpString::from("data"));
    assert_eq!(stream.get_contents().unwrap(), PhpString::from(""));
}

#[test]
fn test_checks_eof() {
    let handle = fopen("php://temp", "w+");
    stream::fwrite(&handle, b"data").unwrap();
    let stream = Stream::create(handle);
    assert!(!stream.eof());
    stream.read(4).unwrap();
    assert!(stream.eof());
    stream.close().unwrap();
}

#[test]
fn test_get_size() {
    let file = file!().strip_prefix("crates/psr7/").unwrap_or(file!());
    let path = format!("{}/{file}", env!("CARGO_MANIFEST_DIR"));
    let size = i64::try_from(fs::metadata(&path).unwrap().len()).unwrap();
    let handle = fopen(&path, "r");
    let stream = Stream::create(handle);
    assert_eq!(stream.get_size().unwrap(), Some(size));
    // Load from cache
    assert_eq!(stream.get_size().unwrap(), Some(size));
    stream.close().unwrap();
}

#[test]
fn test_ensures_size_is_consistent() {
    let h = fopen("php://temp", "w+");
    assert_eq!(stream::fwrite(&h, b"foo").unwrap(), Some(3));
    let stream = Stream::create(h);
    assert_eq!(stream.get_size().unwrap(), Some(3));
    assert_eq!(stream.write(b"test").unwrap(), 4);
    assert_eq!(stream.get_size().unwrap(), Some(7));
    assert_eq!(stream.get_size().unwrap(), Some(7));
    stream.close().unwrap();
}

#[test]
fn test_provides_stream_position() {
    let handle = fopen("php://temp", "w+");
    let stream = Stream::create(handle.clone());
    assert_eq!(stream.tell().unwrap(), 0);
    stream.write(b"foo").unwrap();
    assert_eq!(stream.tell().unwrap(), 3);
    stream.seek(1, Whence::Set).unwrap();
    assert_eq!(stream.tell().unwrap(), 1);
    assert_eq!(
        stream::ftell(&handle).unwrap(),
        Some(stream.tell().unwrap())
    );
    stream.close().unwrap();
}

#[test]
fn test_can_detach_stream() {
    let r = fopen("php://temp", "w+");
    // `Stream::create($r)` is `new Stream($r)`, which keeps try_to_string().
    let stream = Stream::new(r.clone());
    stream.write(b"foo").unwrap();
    assert!(stream.is_readable());
    assert!(stream.detach().unwrap().same(&r));
    stream.detach();
    assert!(!stream.is_readable());
    assert!(!stream.is_writable());
    assert!(!stream.is_seekable());
    assert!(stream.read(10).is_err());
    assert!(stream.write(b"bar").is_err());
    assert!(stream.seek(10, Whence::Set).is_err());
    assert!(stream.tell().is_err());
    assert!(stream.eof());
    assert_eq!(stream.get_size().unwrap(), None);
    assert!(stream.get_contents().is_err());
    // `(string) $stream` throws from PHP 7.4 on.
    assert!(stream.try_to_string().is_err());
}

#[test]
fn test_close_clear_properties() {
    let handle = fopen("php://temp", "r+");
    let stream = Stream::create(handle);
    stream.close().unwrap();
    assert!(!stream.is_seekable());
    assert!(!stream.is_readable());
    assert!(!stream.is_writable());
    assert_eq!(stream.get_size().unwrap(), None);
    assert_eq!(
        stream.get_metadata(None),
        Value::Array(php_value::PhpArray::new())
    );
}
