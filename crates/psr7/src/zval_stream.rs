//! Port of the stream wrapper class in `Stream::openZvalStream()`: a long
//! string as a stream of its own, without a copy into `php://memory`.
//!
//! php-value registers a user stream wrapper for one thread, so each thread
//! registers this one before its first use; an open stream works on every
//! thread. `stream_set_option()` and `stream_truncate()` are left out:
//! php-value has no functions that call them.
//!
//! Upstream: nyholm/psr7 src/Stream.php

use std::sync::Mutex;

use php2rs_compatibility_tools::value::error_handler::silence;
use php2rs_compatibility_tools::value::stream::{
    Resource, WrapperOrOptions, fopen_with_context, stream_context_create,
    stream_context_get_options, stream_context_set_option,
};
use php2rs_compatibility_tools::value::stream_wrapper::{
    Answer, StreamWrapper, stream_wrapper_register,
};
use php2rs_compatibility_tools::value::{Key, PhpArray, PhpString, Value};

use crate::lock::lock;

/// The scheme of the wrapper.
const PROTOCOL: &str = "Nyholm-Psr7-Zval";

/// `openZvalStream($body)`; `None` when the wrapper cannot be used.
pub fn open_zval_stream(body: PhpString) -> Option<Resource> {
    let mut data = PhpArray::new();
    data.insert("data", Value::String(body));
    let mut options = PhpArray::new();
    options.insert(PROTOCOL, Value::Array(data));
    let context = stream_context_create(&options).ok()?;
    let open = || {
        silence(|| fopen_with_context(b"Nyholm-Psr7-Zval://", b"r+", Some(&context)))
            .ok()
            .flatten()
    };
    open().or_else(|| {
        let new = |context| -> Box<dyn StreamWrapper> {
            Box::new(ZvalStream {
                context,
                state: Mutex::new(State::default()),
            })
        };
        stream_wrapper_register(PROTOCOL, "class@anonymous", new).ok()?;
        open()
    })
}

/// `$data` and `$position`.
#[derive(Default)]
struct State {
    data: Vec<u8>,
    position: usize,
}

/// The anonymous class.
struct ZvalStream {
    context: Option<Resource>,
    state: Mutex<State>,
}

impl StreamWrapper for ZvalStream {
    /// Takes the string out of the context.
    fn stream_open(&self, _path: &[u8], _mode: &[u8]) -> Answer<bool> {
        let Some(context) = &self.context else {
            return Ok(false);
        };
        let options = stream_context_get_options(context)?;
        let Some(Value::Array(own)) = options.get(&Key::from(PROTOCOL)) else {
            return Ok(false);
        };
        let Some(Value::String(data)) = own.get(&Key::from("data")) else {
            return Ok(false);
        };
        lock(&self.state).data = data.as_bytes().to_vec();
        let wrapper = WrapperOrOptions::Wrapper(PROTOCOL.as_bytes());
        stream_context_set_option(context, wrapper, Some(b"data"), Some(Value::Null))?;
        Ok(true)
    }

    fn stream_read(&self, count: usize) -> Answer<Option<Vec<u8>>> {
        let mut state = lock(&self.state);
        let rest = state.data.get(state.position..).unwrap_or_default();
        let result = rest[..count.min(rest.len())].to_vec();
        state.position += result.len();
        drop(state);
        Ok(Some(result))
    }

    /// `substr_replace()`: a position after the end adds to the end.
    fn stream_write(&self, data: &[u8]) -> Answer<Option<usize>> {
        let mut state = lock(&self.state);
        let start = state.position.min(state.data.len());
        let end = (start + data.len()).min(state.data.len());
        state.data.splice(start..end, data.iter().copied());
        state.position += data.len();
        drop(state);
        Ok(Some(data.len()))
    }

    fn stream_tell(&self) -> Answer<Option<i64>> {
        Ok(Some(int(lock(&self.state).position)))
    }

    fn stream_eof(&self) -> Answer<bool> {
        let state = lock(&self.state);
        Ok(state.data.len() <= state.position)
    }

    fn stream_stat(&self) -> Answer<Option<PhpArray>> {
        let size = int(lock(&self.state).data.len());
        let mut stat = PhpArray::new();
        for (name, value) in [
            // POSIX_S_IFREG | 0666
            ("mode", 33206),
            ("nlink", 1),
            ("rdev", -1),
            ("size", size),
            ("blksize", -1),
            ("blocks", -1),
        ] {
            stat.insert(name, Value::Int(value));
        }
        Ok(Some(stat))
    }

    fn stream_seek(&self, offset: i64, whence: i64) -> Answer<bool> {
        let mut state = lock(&self.state);
        let length = int(state.data.len());
        let position = match whence {
            0 if (0..=length).contains(&offset) => Some(offset),
            1 if offset >= 0 => int(state.position).checked_add(offset),
            2 if offset < 0 => length.checked_add(offset).filter(|&at| at >= 0),
            _ => None,
        };
        let position = position.and_then(|at| usize::try_from(at).ok());
        if let Some(position) = position {
            state.position = position;
        }
        drop(state);
        Ok(position.is_some())
    }
}

/// `strlen()`.
fn int(length: usize) -> i64 {
    i64::try_from(length).unwrap_or(i64::MAX)
}
