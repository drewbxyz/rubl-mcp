//! Stderr logging utilities.
//!
//! MCP clients capture stderr for debugging, making it useful for
//! diagnosing server issues.

const PREFIX: &str = "rubl";

/// Logs an informational message to stderr.
pub(crate) fn info(message: impl std::fmt::Display) {
    eprintln!("[{PREFIX}] {message}");
}

/// Logs an error message to stderr.
pub(crate) fn error(message: impl std::fmt::Display) {
    eprintln!("[{PREFIX}] ERROR: {message}");
}

/// Logs a panic message to stderr (used by the panic hook to capture crashes).
pub(crate) fn panic(message: impl std::fmt::Display) {
    eprintln!("[{PREFIX}] PANIC: {message}");
}

