//! Helpers shared by the tests.
//!
//! Upstream: none

use php2rs_compatibility_tools::value::Thrown;

/// Asserts that `result` is the exception `class` with `message`
/// (`expectException()` and `expectExceptionMessage()`).
#[track_caller]
pub fn assert_thrown<T>(result: Result<T, Thrown>, class: &str, message: &str) {
    match result {
        Ok(_) => panic!("expected {class}: {message}"),
        Err(e) => assert_eq!(
            (
                e.class.as_str(),
                String::from_utf8_lossy(e.message.as_bytes()).as_ref()
            ),
            (class, message)
        ),
    }
}

/// Asserts that `result` is an exception of `class`
/// (`expectException()` alone).
#[track_caller]
pub fn assert_throws<T>(result: Result<T, Thrown>, class: &str) {
    match result {
        Ok(_) => panic!("expected {class}"),
        Err(e) => assert_eq!(e.class, class),
    }
}
