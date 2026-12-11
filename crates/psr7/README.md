# nyholm/psr7

Private workspace crate: a port of `nyholm/psr7` 1.8.3 (`26c15816`), the
PSR-7 implementation symfony/http-client's Psr18Client tests use. MIT;
nyholm/psr7 copyright Tobias Nyholm. Unofficial.

## Status

| Upstream | Rust | Tests |
|---|---|---|
| `Stream`, `StreamTrait` | `stream.rs` | StreamTest 11 ported, 2 n/a (user stream wrappers) |
| `MessageTrait`, `Request`, `RequestTrait` | `message_trait.rs`, `request.rs` | RequestTest 38/38 |
| `Response` | `response.rs` | ResponseTest 40/40 |
| `Uri` | `uri.rs` | UriTest 30 ported, 5 n/a (non-string arguments) |
| `Factory\Psr17Factory` | `factory/psr17_factory.rs` | Psr17FactoryTest 1/1; the request, response, stream and URI factories only |
| `ServerRequest`, `UploadedFile` | not ported | ServerRequestTest 11, UploadedFileTest 15 pending |
| `Factory\HttplugFactory` (php-http/message-factory) | not ported | HttplugFactoryTest 4 pending |

`parity/nyholm/psr7.tsv`: 157 tests, 120 ported, 7 n/a, 30 pending.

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
