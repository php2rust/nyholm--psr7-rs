//! Port of Stream.php and StreamTrait.php: a PSR-7 stream over a PHP
//! stream resource.
//!
//! The resource is a php-value [`Resource`]. The size is `fstat()`'s, or for
//! a stream of another crate that has no `fstat()` the end offset, found by
//! seeking.
//!
//! Upstream: nyholm/psr7 src/Stream.php src/StreamTrait.php

use std::sync::{Arc, Mutex};

use php2rs_compatibility_tools::value::stream::{self, Resource};
use php2rs_compatibility_tools::value::{Key, PhpArray, PhpString, Thrown, Value};
use psr_http_message::{Stream as PsrStream, StreamInterface, Whence};

use crate::exception;
use crate::lock::lock;
use crate::zval_stream::open_zval_stream;

/// The length from which a string gets a stream of its own.
const ZVAL_LENGTH: usize = 200_000;

/// `READ_WRITE_HASH['read']`: the modes a stream can be read in.
const READ_MODES: &[&[u8]] = &[
    b"r", b"w+", b"r+", b"x+", b"c+", b"rb", b"w+b", b"r+b", b"x+b", b"c+b", b"rt", b"w+t", b"r+t",
    b"x+t", b"c+t", b"a+",
];

/// `READ_WRITE_HASH['write']`: the modes a stream can be written in.
const WRITE_MODES: &[&[u8]] = &[
    b"w", b"w+", b"rw", b"r+", b"x+", b"c+", b"wb", b"w+b", b"r+b", b"x+b", b"c+b", b"w+t", b"r+t",
    b"x+t", b"c+t", b"a", b"a+",
];

/// The `$body` of `Stream::create()`.
pub enum StreamBody {
    /// A string, copied into a new memory stream.
    String(PhpString),
    /// A stream resource.
    Resource(Resource),
    /// A `StreamInterface`, given back as it is.
    Stream(PsrStream),
}

impl From<&str> for StreamBody {
    fn from(body: &str) -> Self {
        Self::String(body.into())
    }
}

impl From<&[u8]> for StreamBody {
    fn from(body: &[u8]) -> Self {
        Self::String(body.into())
    }
}

impl From<PhpString> for StreamBody {
    fn from(body: PhpString) -> Self {
        Self::String(body)
    }
}

impl From<Resource> for StreamBody {
    fn from(body: Resource) -> Self {
        Self::Resource(body)
    }
}

impl From<PsrStream> for StreamBody {
    fn from(body: PsrStream) -> Self {
        Self::Stream(body)
    }
}

/// `$this->uri`: not read yet (`null`), none (`false`) or the URI.
#[derive(Clone)]
enum UriState {
    Unknown,
    None,
    Some(PhpString),
}

/// What the stream's mode allows (`$readable`, `$writable`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Access {
    None,
    Read,
    Write,
    ReadWrite,
}

impl Access {
    /// `isset(self::READ_WRITE_HASH[...][$mode])`.
    fn of_mode(mode: &[u8]) -> Self {
        match (READ_MODES.contains(&mode), WRITE_MODES.contains(&mode)) {
            (true, true) => Self::ReadWrite,
            (true, false) => Self::Read,
            (false, true) => Self::Write,
            (false, false) => Self::None,
        }
    }

    const fn readable(self) -> bool {
        matches!(self, Self::Read | Self::ReadWrite)
    }

    const fn writable(self) -> bool {
        matches!(self, Self::Write | Self::ReadWrite)
    }
}

struct State {
    stream: Option<Resource>,
    seekable: bool,
    access: Access,
    uri: UriState,
    size: Option<i64>,
}

/// `Nyholm\Psr7\Stream`: the body of a message, over a string or a PHP stream
/// resource.
pub struct Stream {
    state: Mutex<State>,
}

/// `Stream is detached`.
fn detached() -> Thrown {
    exception::runtime("Stream is detached")
}

/// `error_get_last()['message'] ?? ''` after a failed call: the last
/// warning the stream function raised.
fn last_error() -> String {
    stream::take_warnings().pop().unwrap_or_default()
}

impl Stream {
    /// `Nyholm\Psr7\Stream`.
    pub const CLASS: &'static str = "Nyholm\\Psr7\\Stream";

    /// `new Stream($body)`: a stream over the resource. PHP throws
    /// `InvalidArgumentException` for a value that is not a resource; a
    /// [`Resource`] always is one.
    #[expect(
        clippy::disallowed_types,
        reason = "a PSR-7 stream is a shared handle (psr_http_message::Stream)"
    )]
    pub fn new(body: Resource) -> Arc<Self> {
        let meta = stream::stream_get_meta_data(&body).unwrap_or_default();
        let seekable = matches!(meta.get(&Key::from("seekable")), Some(Value::Bool(true)))
            && stream::fseek(&body, 0, 1).ok() == Some(0);
        let mode = match meta.get(&Key::from("mode")) {
            Some(Value::String(mode)) => mode.as_bytes().to_vec(),
            _ => Vec::new(),
        };
        Arc::new(Self {
            state: Mutex::new(State {
                stream: Some(body),
                seekable,
                access: Access::of_mode(&mode),
                uri: UriState::Unknown,
                size: None,
            }),
        })
    }

    /// `Stream::create($body)`: a stream given back as it is, a string in
    /// a new `php://memory` stream (at position 0), a long one in a stream
    /// of its own, or a resource in a new `Stream`.
    pub fn create(body: impl Into<StreamBody>) -> PsrStream {
        match body.into() {
            StreamBody::Stream(stream) => stream,
            StreamBody::Resource(resource) => Self::new(resource),
            StreamBody::String(body) => {
                let zval = (body.as_bytes().len() >= ZVAL_LENGTH)
                    .then(|| open_zval_stream(body.clone()))
                    .flatten();
                Self::new(zval.unwrap_or_else(|| memory_stream(body.as_bytes())))
            }
        }
    }

    /// The resource, or "Stream is detached".
    fn resource(&self) -> Result<Resource, Thrown> {
        lock(&self.state).stream.clone().ok_or_else(detached)
    }

    /// `getUri()`: the `uri` metadata, read once.
    fn uri(&self) -> Option<PhpString> {
        let known = lock(&self.state).uri.clone();
        let uri = match known {
            UriState::Some(uri) => return Some(uri),
            UriState::None => return None,
            UriState::Unknown => match self.get_metadata(Some(b"uri")) {
                Value::String(uri) => UriState::Some(uri),
                _ => UriState::None,
            },
        };
        lock(&self.state).uri = uri.clone();
        match uri {
            UriState::Some(uri) => Some(uri),
            _ => None,
        }
    }
}

/// `fopen('php://memory', 'r+')`, `fwrite()` and `fseek(0)`.
fn memory_stream(bytes: &[u8]) -> Resource {
    // php://memory always opens; a temp stream holds the same bytes.
    let Ok(Some(resource)) = stream::fopen(b"php://memory", b"r+") else {
        return stream::temp_stream(bytes);
    };
    if stream::fwrite(&resource, bytes).is_err() || stream::fseek(&resource, 0, 0).is_err() {
        return stream::temp_stream(bytes);
    }
    resource
}

impl Drop for Stream {
    /// `__destruct()`: closes the resource.
    fn drop(&mut self) {
        let _ = self.close();
    }
}

/// `fstat($stream)['size']`.
fn fstat_size(resource: &Resource) -> Result<Option<i64>, Thrown> {
    match stream::fstat(resource) {
        Ok(stat) => Ok(stat.and_then(|stat| match stat.get(&Key::from("size")) {
            Some(Value::Int(size)) => Some(*size),
            _ => None,
        })),
        // A stream of another crate without `fstat()`.
        Err(e) if e.class == "LogicException" => Ok(end_offset(resource)),
        Err(e) => Err(e),
    }
}

/// The end offset; the position and end-of-file state are kept.
fn end_offset(resource: &Resource) -> Option<i64> {
    let position = stream::ftell(resource).ok()??;
    let eof = stream::feof(resource).ok()?;
    if stream::fseek(resource, 0, 2).ok()? != 0 {
        return None;
    }
    let size = stream::ftell(resource).ok()?;
    stream::fseek(resource, position, 0).ok()?;
    if eof {
        // A read at the end sets the end-of-file flag again.
        let _ = stream::fread(resource, 1);
    }
    let _ = stream::take_warnings();
    size
}

impl StreamInterface for Stream {
    /// `__toString()`: the whole stream from the start (from the current
    /// position when it cannot seek), or what seeking or reading throws:
    /// PHP 7.4 and later let the exception out.
    fn to_php_string(&self) -> Result<PhpString, Thrown> {
        if self.is_seekable() {
            self.seek(0, Whence::Set)?;
        }
        self.get_contents()
    }

    fn close(&self) -> Result<(), Thrown> {
        let resource = lock(&self.state).stream.clone();
        if let Some(resource) = resource {
            if resource.is_open() {
                stream::fclose(&resource)?;
            }
            self.detach();
        }
        Ok(())
    }

    fn detach(&self) -> Option<Resource> {
        let mut state = lock(&self.state);
        let result = state.stream.take();
        if result.is_some() {
            state.size = None;
            state.uri = UriState::Unknown;
            state.access = Access::None;
            state.seekable = false;
        }
        drop(state);
        result
    }

    /// A copy holds the same resource.
    fn detach_clone(&self) -> Result<Option<Resource>, Thrown> {
        Ok(lock(&self.state).stream.clone())
    }

    fn get_size(&self) -> Result<Option<i64>, Thrown> {
        let resource = {
            let state = lock(&self.state);
            if state.size.is_some() {
                return Ok(state.size);
            }
            let resource = state.stream.clone();
            drop(state);
            let Some(resource) = resource else {
                return Ok(None);
            };
            resource
        };
        // `clearstatcache(true, $uri)`: php-value keeps no stat cache.
        let _ = self.uri();
        let size = fstat_size(&resource)?;
        if size.is_some() {
            lock(&self.state).size = size;
        }
        Ok(size)
    }

    fn tell(&self) -> Result<i64, Thrown> {
        let resource = self.resource()?;
        stream::ftell(&resource)?.ok_or_else(|| {
            exception::runtime(format!(
                "Unable to determine stream position: {}",
                last_error()
            ))
        })
    }

    fn eof(&self) -> bool {
        lock(&self.state)
            .stream
            .clone()
            .is_none_or(|resource| stream::feof(&resource).unwrap_or(true))
    }

    fn is_seekable(&self) -> bool {
        lock(&self.state).seekable
    }

    fn seek(&self, offset: i64, whence: Whence) -> Result<(), Thrown> {
        let (resource, seekable) = {
            let state = lock(&self.state);
            (state.stream.clone().ok_or_else(detached)?, state.seekable)
        };
        if !seekable {
            return Err(exception::runtime("Stream is not seekable"));
        }
        if stream::fseek(&resource, offset, whence.as_int())? == -1 {
            return Err(exception::runtime(format!(
                "Unable to seek to stream position \"{offset}\" with whence {}",
                whence.as_int()
            )));
        }
        Ok(())
    }

    fn is_writable(&self) -> bool {
        lock(&self.state).access.writable()
    }

    fn write(&self, string: &[u8]) -> Result<i64, Thrown> {
        let resource = {
            let mut state = lock(&self.state);
            let resource = state.stream.clone().ok_or_else(detached)?;
            if !state.access.writable() {
                return Err(exception::runtime("Cannot write to a non-writable stream"));
            }
            // The size is unknown after a write.
            state.size = None;
            resource
        };
        let _ = stream::take_warnings();
        stream::fwrite(&resource, string)?.ok_or_else(|| {
            exception::runtime(format!("Unable to write to stream: {}", last_error()))
        })
    }

    fn is_readable(&self) -> bool {
        lock(&self.state).access.readable()
    }

    fn read(&self, length: i64) -> Result<PhpString, Thrown> {
        let (resource, readable) = {
            let state = lock(&self.state);
            (
                state.stream.clone().ok_or_else(detached)?,
                state.access.readable(),
            )
        };
        if !readable {
            return Err(exception::runtime("Cannot read from non-readable stream"));
        }
        let _ = stream::take_warnings();
        stream::fread(&resource, length)?.ok_or_else(|| {
            exception::runtime(format!("Unable to read from stream: {}", last_error()))
        })
    }

    /// `getContents()`: a warning of `stream_get_contents()` becomes a
    /// `RuntimeException` (upstream's error handler).
    fn get_contents(&self) -> Result<PhpString, Thrown> {
        let resource = self.resource()?;
        let _ = stream::take_warnings();
        let contents = stream::stream_get_contents(&resource, None, -1).map_err(|e| {
            exception::runtime(format!("Unable to read stream contents: {}", e.message))
        })?;
        if let Some(warning) = stream::take_warnings().into_iter().next() {
            return Err(exception::runtime(format!(
                "Unable to read stream contents: {warning}"
            )));
        }
        Ok(contents.unwrap_or_default())
    }

    /// `getMetadata($key)`. Once detached, PHP answers `$key ? null : []`:
    /// a key that is `''` or `'0'` gets the empty array.
    fn get_metadata(&self, key: Option<&[u8]>) -> Value {
        let Some(resource) = lock(&self.state).stream.clone() else {
            return match key {
                Some(key) if !key.is_empty() && key != b"0" => Value::Null,
                _ => Value::Array(PhpArray::new()),
            };
        };
        let meta = stream::stream_get_meta_data(&resource).unwrap_or_default();
        match key {
            None => Value::Array(meta),
            Some(key) => meta
                .get(&Key::from(PhpString::from(key)))
                .cloned()
                .unwrap_or(Value::Null),
        }
    }
}
