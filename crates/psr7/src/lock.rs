//! A lock that stays usable after a panic, as a PHP object's state stays
//! usable after an exception.
//!
//! Upstream: none

use std::sync::{Mutex, MutexGuard, PoisonError};

/// Locks `mutex`, also when a panic poisoned it.
#[expect(
    clippy::disallowed_methods,
    reason = "the state of a PHP object stays usable after an exception, as in PHP"
)]
pub fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}
