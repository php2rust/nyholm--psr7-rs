//! Port of tests/UploadedFileTest.php.
//!
//! `tempnam()` is a new empty file in the temporary directory, deleted
//! when the test ends (`tearDown()`).
//!
//! Upstream: nyholm/psr7 tests/UploadedFileTest.php

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::{env, fs, process};

use php2rs_compatibility_tools::value as php_value;
use php2rs_compatibility_tools::value::object::StdClass;
use php2rs_compatibility_tools::value::stream::{self, Resource};
use php2rs_compatibility_tools::value::{PhpArray, Value};
use php2rs_nyholm_psr7::{Psr17Factory, Stream, StreamOrFile, UploadedFile};
use psr_http_factory::StreamFactoryInterface;
use psr_http_message::UploadedFileInterface;
use rstest::rstest;

/// A file `tempnam(sys_get_temp_dir(), $prefix)` gives, deleted on drop.
struct TempFile(PathBuf);

impl TempFile {
    fn new(prefix: &str) -> Self {
        static COUNTER: AtomicUsize = AtomicUsize::new(0);
        let path = env::temp_dir().join(format!(
            "{prefix}{}-{}",
            process::id(),
            COUNTER.fetch_add(1, Ordering::Relaxed)
        ));
        fs::write(&path, b"").unwrap();
        Self(path)
    }

    fn path(&self) -> &Path {
        &self.0
    }

    fn value(&self) -> Value {
        Value::from(self.0.to_string_lossy().as_ref())
    }
}

impl Drop for TempFile {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.0);
    }
}

fn temp_stream() -> Resource {
    stream::fopen(b"php://temp", b"wb+").unwrap().unwrap()
}

fn std_object(value: &str) -> Value {
    StdClass::object(PhpArray::list([Value::from(value)]))
}

/// What `$e->getMessage()` holds, for `expectExceptionMessage()`.
#[track_caller]
fn assert_message_contains<T>(result: Result<T, php_value::Thrown>, class: &str, part: &str) {
    match result {
        Ok(_) => panic!("expected {class}"),
        Err(e) => assert_eq!(
            (e.class.as_str(), true),
            (
                class,
                String::from_utf8_lossy(e.message.as_bytes()).contains(part)
            )
        ),
    }
}

#[rstest]
#[case::null(Value::Null)]
#[case::is_true(Value::Bool(true))]
#[case::is_false(Value::Bool(false))]
#[case::int(Value::Int(1))]
#[case::float(Value::Float(1.1))]
#[case::array(Value::Array(PhpArray::list([Value::from("filename")])))]
#[case::object(std_object("filename"))]
fn test_raises_exception_on_invalid_stream_or_file(#[case] stream_or_file: Value) {
    assert_message_contains(
        UploadedFile::new(
            StreamOrFile::Value(stream_or_file),
            &Value::Int(0),
            &Value::Int(0),
            &Value::Null,
            &Value::Null,
        ),
        "InvalidArgumentException",
        "Invalid stream or file provided for UploadedFile",
    );
}

#[rstest]
#[case::null(Value::Null)]
#[case::is_true(Value::Bool(true))]
#[case::is_false(Value::Bool(false))]
#[case::float(Value::Float(1.1))]
#[case::string(Value::from("1"))]
#[case::array(Value::Array(PhpArray::list([Value::Int(1)])))]
#[case::object(StdClass::object(PhpArray::list([Value::Int(1)])))]
#[case::negative(Value::Int(-1))]
#[case::too_big(Value::Int(9))]
fn test_raises_exception_on_invalid_error_status(#[case] status: Value) {
    assert_message_contains(
        UploadedFile::new(
            temp_stream().into(),
            &Value::Int(0),
            &status,
            &Value::Null,
            &Value::Null,
        ),
        "InvalidArgumentException",
        "status",
    );
}

#[rstest]
#[case::is_true(Value::Bool(true))]
#[case::is_false(Value::Bool(false))]
#[case::int(Value::Int(1))]
#[case::float(Value::Float(1.1))]
#[case::array(Value::Array(PhpArray::list([Value::from("string")])))]
#[case::object(std_object("string"))]
fn test_raises_exception_on_invalid_client_filename(#[case] filename: Value) {
    assert_message_contains(
        UploadedFile::new(
            temp_stream().into(),
            &Value::Int(0),
            &Value::Int(0),
            &filename,
            &Value::Null,
        ),
        "InvalidArgumentException",
        "filename",
    );
}

#[rstest]
#[case::is_true(Value::Bool(true))]
#[case::is_false(Value::Bool(false))]
#[case::int(Value::Int(1))]
#[case::float(Value::Float(1.1))]
#[case::array(Value::Array(PhpArray::list([Value::from("string")])))]
#[case::object(std_object("string"))]
fn test_raises_exception_on_invalid_client_media_type(#[case] media_type: Value) {
    assert_message_contains(
        UploadedFile::new(
            temp_stream().into(),
            &Value::Int(0),
            &Value::Int(0),
            &Value::from("foobar.baz"),
            &media_type,
        ),
        "InvalidArgumentException",
        "media type",
    );
}

#[test]
fn test_get_stream_returns_original_stream_object() {
    let stream = Stream::create("");
    let upload = UploadedFile::create(stream.clone(), 0, 0).unwrap();

    assert!(Arc::ptr_eq(&stream, &upload.get_stream().unwrap()));
}

#[test]
fn test_get_stream_returns_wrapped_php_stream() {
    let stream = temp_stream();
    let upload = UploadedFile::create(stream.clone(), 0, 0).unwrap();

    let upload_stream = upload.get_stream().unwrap().detach().unwrap();

    assert!(upload_stream.same(&stream));
}

#[test]
fn test_get_stream() {
    let file = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/resources/foo.txt");
    let upload = UploadedFile::create(file, 0, 0).unwrap();

    let stream = upload.get_stream().unwrap();

    assert_eq!("Foobar\n", stream.to_php_string().unwrap().to_string());
}

#[test]
fn test_successful() {
    let stream = Stream::create("Foo bar!");
    let upload = UploadedFile::new(
        stream.clone().into(),
        &stream.get_size().unwrap().map_or(Value::Null, Value::Int),
        &Value::Int(0),
        &Value::from("filename.txt"),
        &Value::from("text/plain"),
    )
    .unwrap();
    let to = TempFile::new("successful");

    upload.move_to_value(&to.value()).unwrap();

    assert_eq!(
        (
            stream.get_size().unwrap(),
            Some("filename.txt".into()),
            Some("text/plain".into()),
            stream.to_php_string().unwrap().to_string(),
        ),
        (
            upload.get_size(),
            upload.get_client_filename(),
            upload.get_client_media_type(),
            String::from_utf8(fs::read(to.path()).unwrap()).unwrap(),
        )
    );
}

#[rstest]
#[case::null(Value::Null)]
#[case::is_true(Value::Bool(true))]
#[case::is_false(Value::Bool(false))]
#[case::int(Value::Int(1))]
#[case::float(Value::Float(1.1))]
#[case::empty(Value::from(""))]
#[case::array(Value::Array(PhpArray::list([Value::from("filename")])))]
#[case::object(std_object("filename"))]
fn test_move_raises_exception_for_invalid_path(#[case] path: Value) {
    let stream = Psr17Factory.create_stream(b"Foo bar!").unwrap();
    let upload = UploadedFile::create(stream, 0, 0).unwrap();

    assert_message_contains(
        upload.move_to_value(&path),
        "InvalidArgumentException",
        "path",
    );
}

#[test]
fn test_move_cannot_be_called_more_than_once() {
    let stream = Psr17Factory.create_stream(b"Foo bar!").unwrap();
    let upload = UploadedFile::create(stream, 0, 0).unwrap();
    let to = TempFile::new("diac");
    upload.move_to_value(&to.value()).unwrap();
    assert!(to.path().exists());

    assert_message_contains(
        upload.move_to_value(&to.value()),
        "RuntimeException",
        "moved",
    );
}

#[test]
fn test_cannot_retrieve_stream_after_move() {
    let stream = Psr17Factory.create_stream(b"Foo bar!").unwrap();
    let upload = UploadedFile::create(stream, 0, 0).unwrap();
    let to = TempFile::new("diac");
    upload.move_to_value(&to.value()).unwrap();
    assert!(to.path().exists());

    assert_message_contains(upload.get_stream(), "RuntimeException", "moved");
}

#[rstest]
#[case::upload_err_ini_size(1)]
#[case::upload_err_form_size(2)]
#[case::upload_err_partial(3)]
#[case::upload_err_no_file(4)]
#[case::upload_err_no_tmp_dir(6)]
#[case::upload_err_cant_write(7)]
#[case::upload_err_extension(8)]
fn test_constructor_does_not_raise_exception_for_invalid_stream_when_error_status_present(
    #[case] status: i64,
) {
    let uploaded_file = UploadedFile::create("not ok", 0, status).unwrap();

    assert_eq!(status, uploaded_file.get_error());
}

#[rstest]
#[case::upload_err_ini_size(1)]
#[case::upload_err_form_size(2)]
#[case::upload_err_partial(3)]
#[case::upload_err_no_file(4)]
#[case::upload_err_no_tmp_dir(6)]
#[case::upload_err_cant_write(7)]
#[case::upload_err_extension(8)]
fn test_move_to_raises_exception_when_error_status_present(#[case] status: i64) {
    let uploaded_file = UploadedFile::create("not ok", 0, status).unwrap();

    let target = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/not-created");
    assert_message_contains(
        uploaded_file.move_to(target.as_bytes()),
        "RuntimeException",
        "upload error",
    );
}

#[rstest]
#[case::upload_err_ini_size(1)]
#[case::upload_err_form_size(2)]
#[case::upload_err_partial(3)]
#[case::upload_err_no_file(4)]
#[case::upload_err_no_tmp_dir(6)]
#[case::upload_err_cant_write(7)]
#[case::upload_err_extension(8)]
fn test_get_stream_raises_exception_when_error_status_present(#[case] status: i64) {
    let uploaded_file = UploadedFile::create("not ok", 0, status).unwrap();

    assert_message_contains(
        uploaded_file.get_stream(),
        "RuntimeException",
        "upload error",
    );
}

#[test]
fn test_move_to_creates_stream_if_only_a_filename_was_provided() {
    let from = TempFile::new("copy_from");
    let to = TempFile::new("copy_to");
    let this_file = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/uploaded_file_test.rs");
    fs::copy(this_file, from.path()).unwrap();
    let basename = from
        .path()
        .file_name()
        .unwrap()
        .to_string_lossy()
        .into_owned();

    let uploaded_file = UploadedFile::new(
        from.value().into(),
        &Value::Int(100),
        &Value::Int(0),
        &Value::from(basename.as_str()),
        &Value::from("text/plain"),
    )
    .unwrap();
    uploaded_file.move_to_value(&to.value()).unwrap();

    assert_eq!(fs::read(this_file).unwrap(), fs::read(to.path()).unwrap());
}
