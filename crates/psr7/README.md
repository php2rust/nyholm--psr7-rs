# nyholm/psr7

Private workspace crate: a port of `nyholm/psr7` 1.8.3 (`26c15816`), the
PSR-7 implementation symfony/http-client's Psr18Client tests and
symfony/psr-http-message-bridge use. MIT;
nyholm/psr7 copyright Tobias Nyholm. Unofficial.

## Status

| Upstream | Rust | Tests |
|---|---|---|
| `Stream`, `StreamTrait` | `stream.rs` | StreamTest 11 ported, 2 n/a (user stream wrappers) |
| `MessageTrait`, `Request`, `RequestTrait` | `message_trait.rs`, `request.rs` | RequestTest 38/38 |
| `Response` | `response.rs` | ResponseTest 40/40 |
| `Uri` | `uri.rs` | UriTest 30 ported, 5 n/a (non-string arguments) |
| `ServerRequest` | `server_request.rs` | ServerRequestTest 11/11 |
| `UploadedFile` | `uploaded_file.rs` | UploadedFileTest 15/15 |
| `Factory\Psr17Factory` | `factory/psr17_factory.rs` | Psr17FactoryTest 1/1; every PSR-17 factory |
| `Factory\HttplugFactory` | `factory/httplug_factory.rs` | HttplugFactoryTest 4/4 |

`parity/nyholm/psr7.tsv`: 157 tests, 150 ported, 7 n/a.

## Rust shape

- Requests and responses are values; `with*()` returns a copy, and the
  copy shares the body stream and the URI handle. A method that upstream
  answers with `$this` gives an equal copy with the same handles.
- Streams and URIs are the shared handles of psr-http-message
  (`Arc<dyn StreamInterface>`, `Arc<dyn UriInterface>`); a `Uri` gives
  its own handle back from a `with*()` call that changes nothing.
- The PSR-7 trait methods that cannot throw keep the message unchanged
  where upstream throws; the inherent `try_*` methods give the exception.
- `Stream::create()` puts every string into `php://memory`: upstream uses
  a private user stream wrapper for strings of 200000 bytes or more, and
  php-value has no user stream wrappers.
- `createResponse()` with no reason phrase (`None`) gets the standard
  phrase; with `Some(b"")` the phrase stays empty, as upstream tells the
  two apart with `func_num_args()`.
- `ServerRequest` holds a `Request` for the message and request parts.
- `HttplugFactory` has the methods of php-http/message-factory's
  `MessageFactory`, `StreamFactory` and `UriFactory` but implements no
  trait: that package is deprecated and has no port. The
  `E_USER_DEPRECATED` notice upstream raises when the class loads is not
  raised (php-value's error handler has no such level).
- `UploadedFile::new()` takes PHP values, as upstream checks their types
  (`StreamOrFile::Stream` for a `StreamInterface`); `move_to_value()` is
  `moveTo()` with any value. A file is moved with `rename()`, as upstream
  does under the CLI SAPI.
