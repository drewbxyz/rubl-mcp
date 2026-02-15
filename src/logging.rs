//! Stderr logging utilities.
//!
//! MCP clients capture stderr for debugging, making it useful for
//! diagnosing server issues.

const PREFIX: &str = "rubl";

pub fn info(message: impl std::fmt::Display) {
    eprintln!("[{PREFIX}] {message}");
}

pub fn error(message: impl std::fmt::Display) {
    eprintln!("[{PREFIX}] ERROR: {message}");
}

// Used by panic hook to capture crashes.
pub fn panic(message: impl std::fmt::Display) {
    eprintln!("[{PREFIX}] PANIC: {message}");
}

#[expect(dead_code, reason = "reserved for future use")]
pub fn warn(message: impl std::fmt::Display) {
    eprintln!("[{PREFIX}] WARN: {message}");
}
