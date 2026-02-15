//! Stderr logging utilities.
//!
//! MCP clients capture stderr for debugging, making it useful for
//! diagnosing server issues.

const PREFIX: &str = "rubl";

pub(crate) fn info(message: impl std::fmt::Display) {
    eprintln!("[{PREFIX}] {message}");
}

pub(crate) fn error(message: impl std::fmt::Display) {
    eprintln!("[{PREFIX}] ERROR: {message}");
}

// Used by panic hook to capture crashes.
pub(crate) fn panic(message: impl std::fmt::Display) {
    eprintln!("[{PREFIX}] PANIC: {message}");
}

#[expect(dead_code, reason = "reserved for future use")]
pub(crate) fn warn(message: impl std::fmt::Display) {
    eprintln!("[{PREFIX}] WARN: {message}");
}
