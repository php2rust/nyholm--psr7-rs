# Differences from PHP

This is the list of the known differences between `php2rs-nyholm-psr7` and `nyholm/psr7` 1.8.3.
Each one has its reason, and the test that fixes the behaviour of the port.
"Types" in the last column means that the compiler enforces it.

Review: the list was made from the source, the notes and the tests of the port on
2026-12-26. It waits for the approval of the owner.

| No. | In PHP | In this port | Reason | Test |
|---|---|---|---|---|
| 1 | `withScheme()`, `withHost()`, `withPath()`, `withQuery()` and `withFragment()` throw an `InvalidArgumentException` for a value that is not a string. | Such a value does not compile. The five upstream tests are n/a. | Rust types. | Types |
| 2 | A `with*()` method that changes nothing returns the same message object. | It returns an equal copy with the same body and URI handles. For a URI, it returns the same handle. | A message is a Rust value. | `request_test.rs::test_same_instance_when_same_uri`, `response_test.rs::test_same_instance_when_same_protocol` |
| 3 | `moveTo()` uses `move_uploaded_file()` in a web server and `rename()` on the command line. | It always uses `rename()`. | A Rust process has no list of uploaded files. | `uploaded_file_test.rs` |
| 4 | `createResponse()` finds out with `func_num_args()` if a reason phrase was given. | `None` means that it was not given. An empty phrase stays empty. | Rust functions have a fixed number of arguments. | `factory/psr17_factory_test.rs` |
| 5 | `HttplugFactory` implements three interfaces of `php-http/message-factory`. | It has the same methods, but implements no trait. | Upstream deprecated that package, and it has no port. | `factory/httplug_factory_test.rs` |
| 6 | The deprecation notice of `HttplugFactory` occurs one time, when PHP loads the class. | It occurs at the first method call of each thread. | Rust does not load classes. | `httplug_factory_test.rs::the_first_use_raises_the_deprecation_notice` |
| 7 | `fstat()` gives the size of each stream. | For a stream of another crate without `fstat()`, the size is the end offset, which the port finds with a seek. It puts the position back. | Such a stream does not have to answer `fstat()`. | `stream_test.rs` |
| 8 | The wrapper for strings of 200000 bytes or more has `stream_set_option()` and `stream_truncate()`. | The port does not have these two methods. | No function of the port calls them. | `stream_test.rs::a_long_string_is_changed_in_place` |
