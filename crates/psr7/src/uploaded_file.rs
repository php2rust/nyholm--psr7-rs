//! Port of UploadedFile.php: a file uploaded with a request, over a file
//! name or a stream.
//!
//! The constructor takes PHP values, as upstream checks their types; a
//! `StreamInterface` is [`StreamOrFile::Stream`].
//!
//! Upstream: nyholm/psr7 src/UploadedFile.php

use std::sync::Mutex;
use std::{fs, io};

use php2rs_compatibility_tools::value::stream::{self, Resource};
use php2rs_compatibility_tools::value::{PhpString, Thrown, Value};
use psr_http_message::{Stream as PsrStream, UploadedFileInterface};

use crate::exception;
use crate::lock::lock;
use crate::stream::Stream;

/// PHP's `UPLOAD_ERR_OK`.
pub const UPLOAD_ERR_OK: i64 = 0;

/// `ERRORS`: `UPLOAD_ERR_OK` to `UPLOAD_ERR_EXTENSION`, without 5.
const ERRORS: [i64; 8] = [0, 1, 2, 3, 4, 6, 7, 8];

/// The `$streamOrFile` of the constructor.
#[derive(Clone)]
pub enum StreamOrFile {
    /// A PHP value: a file name, a stream resource, or another value
    /// (an error unless the upload failed).
    Value(Value),
    /// A `StreamInterface`.
    Stream(PsrStream),
}

impl From<PsrStream> for StreamOrFile {
    fn from(stream: PsrStream) -> Self {
        Self::Stream(stream)
    }
}

impl From<Value> for StreamOrFile {
    fn from(value: Value) -> Self {
        Self::Value(value)
    }
}

impl From<&str> for StreamOrFile {
    fn from(file: &str) -> Self {
        Self::Value(Value::from(file))
    }
}

impl From<Resource> for StreamOrFile {
    fn from(resource: Resource) -> Self {
        Self::Value(Value::Resource(resource))
    }
}

/// `Nyholm\Psr7\UploadedFile`: a file of a form, which can be moved one time.
pub struct UploadedFile {
    client_filename: Option<PhpString>,
    client_media_type: Option<PhpString>,
    error: i64,
    file: Option<PhpString>,
    moved: Mutex<bool>,
    size: i64,
    stream: Option<PsrStream>,
}

impl UploadedFile {
    /// `Nyholm\Psr7\UploadedFile`.
    pub const CLASS: &'static str = "Nyholm\\Psr7\\UploadedFile";

    /// `new UploadedFile($streamOrFile, $size, $errorStatus,
    /// $clientFilename, $clientMediaType)`.
    pub fn new(
        stream_or_file: StreamOrFile,
        size: &Value,
        error_status: &Value,
        client_filename: &Value,
        client_media_type: &Value,
    ) -> Result<Self, Thrown> {
        let error = match error_status {
            Value::Int(error) if ERRORS.contains(error) => *error,
            _ => {
                return Err(exception::invalid_argument(
                    "Upload file error status must be an integer value and one of the \"UPLOAD_ERR_*\" constants",
                ));
            }
        };
        let Value::Int(size) = size else {
            return Err(exception::invalid_argument(
                "Upload file size must be an integer",
            ));
        };
        let client_filename = match client_filename {
            Value::Null => None,
            Value::String(name) => Some(name.clone()),
            _ => {
                return Err(exception::invalid_argument(
                    "Upload file client filename must be a string or null",
                ));
            }
        };
        let client_media_type = match client_media_type {
            Value::Null => None,
            Value::String(media_type) => Some(media_type.clone()),
            _ => {
                return Err(exception::invalid_argument(
                    "Upload file client media type must be a string or null",
                ));
            }
        };

        let mut file = None;
        let mut stream = None;
        if error == UPLOAD_ERR_OK {
            match stream_or_file {
                StreamOrFile::Value(Value::String(name)) if !name.as_bytes().is_empty() => {
                    file = Some(name);
                }
                StreamOrFile::Value(Value::Resource(resource)) => {
                    stream = Some(Stream::create(resource));
                }
                StreamOrFile::Stream(psr_stream) => stream = Some(psr_stream),
                StreamOrFile::Value(_) => {
                    return Err(exception::invalid_argument(
                        "Invalid stream or file provided for UploadedFile",
                    ));
                }
            }
        }

        Ok(Self {
            client_filename,
            client_media_type,
            error,
            file,
            moved: Mutex::new(false),
            size: *size,
            stream,
        })
    }

    /// `new UploadedFile($streamOrFile, $size, $errorStatus)`.
    pub fn create(
        stream_or_file: impl Into<StreamOrFile>,
        size: i64,
        error_status: i64,
    ) -> Result<Self, Thrown> {
        Self::new(
            stream_or_file.into(),
            &Value::Int(size),
            &Value::Int(error_status),
            &Value::Null,
            &Value::Null,
        )
    }

    /// `validateActive()`.
    fn validate_active(&self) -> Result<(), Thrown> {
        if self.error != UPLOAD_ERR_OK {
            return Err(exception::runtime(
                "Cannot retrieve stream due to upload error",
            ));
        }
        if *lock(&self.moved) {
            return Err(exception::runtime(
                "Cannot retrieve stream after it has already been moved",
            ));
        }
        Ok(())
    }

    /// `moveTo($targetPath)` with any PHP value as the path.
    pub fn move_to_value(&self, target_path: &Value) -> Result<(), Thrown> {
        self.validate_active()?;

        let target_path = match target_path {
            Value::String(path) if !path.as_bytes().is_empty() => path.as_bytes(),
            _ => {
                return Err(exception::invalid_argument(
                    "Invalid path provided for move operation; must be a non-empty string",
                ));
            }
        };

        if let Some(file) = &self.file {
            // 'cli' === PHP_SAPI: rename()
            let from = String::from_utf8_lossy(file.as_bytes()).into_owned();
            let to = String::from_utf8_lossy(target_path).into_owned();
            if let Err(error) = fs::rename(&from, &to) {
                return Err(exception::runtime(format!(
                    "Uploaded file could not be moved to \"{to}\": rename({from},{to}): {}",
                    io_message(&error)
                )));
            }
        } else {
            let stream = self.get_stream()?;
            if stream.is_seekable() {
                stream.rewind()?;
            }

            let _ = stream::take_warnings();
            let resource = match stream::fopen(target_path, b"w") {
                Ok(Some(resource)) => resource,
                opened => {
                    let message = match opened {
                        Err(unsupported) => unsupported.0,
                        Ok(_) => stream::take_warnings().pop().unwrap_or_default(),
                    };
                    return Err(exception::runtime(format!(
                        "The file \"{}\" cannot be opened: {message}",
                        String::from_utf8_lossy(target_path)
                    )));
                }
            };
            let dest = Stream::create(resource);

            while !stream.eof() {
                if dest.write(stream.read(1_048_576)?.as_bytes())? == 0 {
                    break;
                }
            }
        }
        *lock(&self.moved) = true;
        Ok(())
    }
}

/// The text PHP's warning gives for an I/O error.
fn io_message(error: &io::Error) -> &'static str {
    match error.kind() {
        io::ErrorKind::NotFound => "No such file or directory",
        io::ErrorKind::PermissionDenied => "Permission denied",
        _ => "Operation failed",
    }
}

impl UploadedFileInterface for UploadedFile {
    fn get_stream(&self) -> Result<PsrStream, Thrown> {
        self.validate_active()?;

        if let Some(stream) = &self.stream {
            return Ok(stream.clone());
        }

        let file = self.file.clone().unwrap_or_default();
        let _ = stream::take_warnings();
        match stream::fopen(file.as_bytes(), b"r") {
            Ok(Some(resource)) => Ok(Stream::create(resource)),
            opened => {
                let message = match opened {
                    Err(unsupported) => unsupported.0,
                    Ok(_) => stream::take_warnings().pop().unwrap_or_default(),
                };
                Err(exception::runtime(format!(
                    "The file \"{}\" cannot be opened: {message}",
                    String::from_utf8_lossy(file.as_bytes())
                )))
            }
        }
    }

    fn move_to(&self, target_path: &[u8]) -> Result<(), Thrown> {
        self.move_to_value(&Value::String(target_path.into()))
    }

    fn get_size(&self) -> Option<i64> {
        Some(self.size)
    }

    fn get_error(&self) -> i64 {
        self.error
    }

    fn get_client_filename(&self) -> Option<PhpString> {
        self.client_filename.clone()
    }

    fn get_client_media_type(&self) -> Option<PhpString> {
        self.client_media_type.clone()
    }
}
