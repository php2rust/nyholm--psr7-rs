//! The SPL exceptions the classes throw.
//!
//! Upstream: none

use php2rs_compatibility_tools::value::{PhpString, Thrown};

/// `new \InvalidArgumentException($message)`.
pub fn invalid_argument(message: impl Into<PhpString>) -> Thrown {
    Thrown::new("InvalidArgumentException", message, 0)
}

/// `new \RuntimeException($message)`.
pub fn runtime(message: impl Into<PhpString>) -> Thrown {
    Thrown::new("RuntimeException", message, 0)
}
