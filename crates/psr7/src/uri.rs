//! Port of Uri.php: a PSR-7 URI, parsed with `parse_url()`.
//!
//! A `Uri` lives in an `Arc` (the PSR-7 handle [`PsrUri`]); it keeps a
//! weak reference to itself so that a `with*()` method that changes
//! nothing gives the same handle back, as upstream returns `$this`.
//!
//! Upstream: nyholm/psr7 src/Uri.php

use std::fmt;
use std::sync::{Arc, Weak};

use php2rs_compatibility_tools::value::url::{self, parse_url};
use php2rs_compatibility_tools::value::{PhpString, Thrown};
use psr_http_message::{Uri as PsrUri, UriInterface};

use crate::exception;

/// `SCHEMES`: the default port of each scheme.
const fn default_port(scheme: &[u8]) -> Option<i64> {
    match scheme {
        b"http" => Some(80),
        b"https" => Some(443),
        _ => None,
    }
}

/// `CHAR_UNRESERVED . CHAR_SUB_DELIMS`.
const fn is_unreserved_or_sub_delim(b: u8) -> bool {
    b.is_ascii_alphanumeric()
        || matches!(
            b,
            b'_' | b'-'
                | b'.'
                | b'~'
                | b'!'
                | b'$'
                | b'&'
                | b'\''
                | b'('
                | b')'
                | b'*'
                | b'+'
                | b','
                | b';'
                | b'='
        )
}

/// `CHAR_GEN_DELIMS . CHAR_SUB_DELIMS`.
const fn is_delim(b: u8) -> bool {
    matches!(
        b,
        b':' | b'/'
            | b'?'
            | b'#'
            | b'['
            | b']'
            | b'@'
            | b'!'
            | b'$'
            | b'&'
            | b'\''
            | b'('
            | b')'
            | b'*'
            | b'+'
            | b','
            | b';'
            | b'='
    )
}

/// `rawurlencode()` on every byte that `keep` refuses; a `%` is kept when
/// two hex digits follow it.
fn encode_except(s: &[u8], keep: impl Fn(u8) -> bool) -> Vec<u8> {
    let mut out = Vec::with_capacity(s.len());
    for (i, &b) in s.iter().enumerate() {
        let escape = b == b'%'
            && s.get(i + 1).is_some_and(u8::is_ascii_hexdigit)
            && s.get(i + 2).is_some_and(u8::is_ascii_hexdigit);
        if escape || (b != b'%' && keep(b)) {
            out.push(b);
        } else {
            out.extend(url::rawurlencode(&[b]));
        }
    }
    out
}

/// `filterPath($path)`.
fn filter_path(path: &[u8]) -> Vec<u8> {
    encode_except(path, |b| {
        is_unreserved_or_sub_delim(b) || matches!(b, b':' | b'@' | b'/')
    })
}

/// `filterQueryAndFragment($str)`.
fn filter_query_and_fragment(s: &[u8]) -> Vec<u8> {
    encode_except(s, |b| {
        is_unreserved_or_sub_delim(b) || matches!(b, b':' | b'@' | b'/' | b'?')
    })
}

/// The `preg_replace_callback()` of `withUserInfo()`: every general or
/// sub-delimiter is percent-encoded.
fn encode_user_info(s: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(s.len());
    for &b in s {
        if is_delim(b) {
            out.extend(url::rawurlencode(&[b]));
        } else {
            out.push(b);
        }
    }
    out
}

#[derive(Clone, Default, PartialEq, Eq)]
struct State {
    scheme: Vec<u8>,
    user_info: Vec<u8>,
    host: Vec<u8>,
    port: Option<i64>,
    path: Vec<u8>,
    query: Vec<u8>,
    fragment: Vec<u8>,
}

impl State {
    /// `filterPort($port)`: `None` for the scheme's default port.
    fn filter_port(&self, port: Option<i64>) -> Result<Option<i64>, Thrown> {
        let Some(port) = port else {
            return Ok(None);
        };
        if !(0..=0xffff).contains(&port) {
            return Err(exception::invalid_argument(format!(
                "Invalid port: {port}. Must be between 0 and 65535"
            )));
        }
        Ok((default_port(&self.scheme) != Some(port)).then_some(port))
    }
}

/// `Nyholm\Psr7\Uri`: a URI whose parts are percent-encoded when necessary.
pub struct Uri {
    this: Weak<Self>,
    state: State,
}

impl fmt::Debug for Uri {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_tuple("Uri")
            .field(&String::from_utf8_lossy(self.to_php_string().as_bytes()))
            .finish()
    }
}

impl Uri {
    /// `Nyholm\Psr7\Uri`.
    pub const CLASS: &'static str = "Nyholm\\Psr7\\Uri";

    #[expect(
        clippy::disallowed_types,
        reason = "a Uri lives in an Arc so that with*() can return it as a PSR handle"
    )]
    fn make(state: State) -> PsrUri {
        Arc::new_cyclic(|this| Self {
            this: this.clone(),
            state,
        })
    }

    /// `new Uri($uri)`: `InvalidArgumentException` when `parse_url()`
    /// fails.
    #[expect(
        clippy::new_ret_no_self,
        reason = "a Uri lives in an Arc so that with*() can return it as a PSR handle"
    )]
    pub fn new(uri: &[u8]) -> Result<PsrUri, Thrown> {
        let mut state = State::default();
        if !uri.is_empty() {
            let Some(parts) = parse_url(uri) else {
                return Err(exception::invalid_argument(format!(
                    "Unable to parse URI: \"{}\"",
                    String::from_utf8_lossy(uri)
                )));
            };
            state.scheme = parts
                .scheme
                .map_or_else(Vec::new, |s| s.to_ascii_lowercase());
            state.user_info = parts.user.unwrap_or_default();
            state.host = parts.host.map_or_else(Vec::new, |h| h.to_ascii_lowercase());
            state.port = state.filter_port(parts.port)?;
            state.path = parts.path.as_deref().map_or_else(Vec::new, filter_path);
            state.query = parts
                .query
                .as_deref()
                .map_or_else(Vec::new, filter_query_and_fragment);
            state.fragment = parts
                .fragment
                .as_deref()
                .map_or_else(Vec::new, filter_query_and_fragment);
            if let Some(pass) = parts.pass {
                state.user_info.push(b':');
                state.user_info.extend(pass);
            }
        }
        Ok(Self::make(state))
    }

    /// `$this`, or a copy when the weak reference is gone.
    fn this(&self) -> PsrUri {
        self.this
            .upgrade()
            .map_or_else(|| Self::make(self.state.clone()), |this| this as PsrUri)
    }

    /// The URI with `state`: the same handle when nothing changes.
    fn with_state(&self, state: State) -> PsrUri {
        if state == self.state {
            return self.this();
        }
        Self::make(state)
    }
}

/// `createUriString()`.
fn create_uri_string(
    scheme: &[u8],
    authority: &[u8],
    path: &[u8],
    query: &[u8],
    fragment: &[u8],
) -> Vec<u8> {
    let mut uri = Vec::new();
    if !scheme.is_empty() {
        uri.extend_from_slice(scheme);
        uri.push(b':');
    }
    if !authority.is_empty() {
        uri.extend_from_slice(b"//");
        uri.extend_from_slice(authority);
    }
    if !path.is_empty() {
        if path[0] != b'/' {
            if !authority.is_empty() {
                // If the path is rootless and an authority is present, the
                // path MUST be prefixed by "/".
                uri.push(b'/');
            }
            uri.extend_from_slice(path);
        } else if path.get(1) == Some(&b'/') && authority.is_empty() {
            // If the path starts with more than one "/" and no authority is
            // present, the starting slashes MUST be reduced to one.
            uri.push(b'/');
            uri.extend(path.iter().skip_while(|b| **b == b'/'));
        } else {
            uri.extend_from_slice(path);
        }
    }
    if !query.is_empty() {
        uri.push(b'?');
        uri.extend_from_slice(query);
    }
    if !fragment.is_empty() {
        uri.push(b'#');
        uri.extend_from_slice(fragment);
    }
    uri
}

impl UriInterface for Uri {
    fn get_scheme(&self) -> PhpString {
        self.state.scheme.as_slice().into()
    }

    fn get_authority(&self) -> PhpString {
        let s = &self.state;
        if s.host.is_empty() {
            return PhpString::default();
        }
        let mut authority = Vec::new();
        if !s.user_info.is_empty() {
            authority.extend_from_slice(&s.user_info);
            authority.push(b'@');
        }
        authority.extend_from_slice(&s.host);
        if let Some(port) = s.port {
            authority.extend(format!(":{port}").bytes());
        }
        authority.into()
    }

    fn get_user_info(&self) -> PhpString {
        self.state.user_info.as_slice().into()
    }

    fn get_host(&self) -> PhpString {
        self.state.host.as_slice().into()
    }

    fn get_port(&self) -> Option<i64> {
        self.state.port
    }

    fn get_path(&self) -> PhpString {
        let path = &self.state.path;
        if !path.is_empty() && path[0] != b'/' {
            if !self.state.host.is_empty() {
                // If the path is rootless and an authority is present, the
                // path MUST be prefixed by "/".
                let mut out = vec![b'/'];
                out.extend_from_slice(path);
                return out.into();
            }
        } else if path.get(1) == Some(&b'/') {
            let mut out = vec![b'/'];
            out.extend(path.iter().skip_while(|b| **b == b'/'));
            return out.into();
        }
        path.as_slice().into()
    }

    fn get_query(&self) -> PhpString {
        self.state.query.as_slice().into()
    }

    fn get_fragment(&self) -> PhpString {
        self.state.fragment.as_slice().into()
    }

    fn with_scheme(&self, scheme: &[u8]) -> Result<PsrUri, Thrown> {
        let scheme = scheme.to_ascii_lowercase();
        if self.state.scheme == scheme {
            return Ok(self.this());
        }
        let mut new = self.state.clone();
        new.scheme = scheme;
        new.port = new.filter_port(new.port)?;
        Ok(Self::make(new))
    }

    fn with_user_info(&self, user: &[u8], password: Option<&[u8]>) -> Result<PsrUri, Thrown> {
        let mut info = encode_user_info(user);
        if let Some(password) = password.filter(|p| !p.is_empty()) {
            info.push(b':');
            info.extend(encode_user_info(password));
        }
        let mut new = self.state.clone();
        new.user_info = info;
        Ok(self.with_state(new))
    }

    fn with_host(&self, host: &[u8]) -> Result<PsrUri, Thrown> {
        if host.iter().any(|b| *b < 0x20 || *b == 0x7f) {
            return Err(exception::invalid_argument(
                "Host must not contain control characters",
            ));
        }
        let mut new = self.state.clone();
        new.host = host.to_ascii_lowercase();
        Ok(self.with_state(new))
    }

    fn with_port(&self, port: Option<i64>) -> Result<PsrUri, Thrown> {
        let mut new = self.state.clone();
        new.port = self.state.filter_port(port)?;
        Ok(self.with_state(new))
    }

    fn with_path(&self, path: &[u8]) -> Result<PsrUri, Thrown> {
        let mut new = self.state.clone();
        new.path = filter_path(path);
        Ok(self.with_state(new))
    }

    fn with_query(&self, query: &[u8]) -> Result<PsrUri, Thrown> {
        let mut new = self.state.clone();
        new.query = filter_query_and_fragment(query);
        Ok(self.with_state(new))
    }

    fn with_fragment(&self, fragment: &[u8]) -> PsrUri {
        let mut new = self.state.clone();
        new.fragment = filter_query_and_fragment(fragment);
        self.with_state(new)
    }

    /// `__toString()`.
    fn to_php_string(&self) -> PhpString {
        let s = &self.state;
        create_uri_string(
            &s.scheme,
            &self.get_authority(),
            &s.path,
            &s.query,
            &s.fragment,
        )
        .into()
    }
}
