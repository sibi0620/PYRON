//! Error types for the PYRON native engine.

use std::fmt;

/// Structured errors returned across PYRON's native Rust subsystems.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PyronError {
    InvalidArgument(String),
    NotFound(String),
    VersionMismatch { expected: String, actual: String },
    AlreadyShutdown,
    Internal(String),
}

impl fmt::Display for PyronError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidArgument(msg) => write!(f, "invalid argument: {msg}"),
            Self::NotFound(msg) => write!(f, "resource not found: {msg}"),
            Self::VersionMismatch { expected, actual } => {
                write!(f, "version mismatch: expected {expected}, got {actual}")
            }
            Self::AlreadyShutdown => write!(f, "engine has already been shut down"),
            Self::Internal(msg) => write!(f, "internal engine error: {msg}"),
        }
    }
}

impl std::error::Error for PyronError {}

/// Result alias for native PYRON operations.
pub type PyronResult<T> = Result<T, PyronError>;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn display_messages_are_clear() {
        let err = PyronError::InvalidArgument("negative size".into());
        assert_eq!(err.to_string(), "invalid argument: negative size");

        let vm = PyronError::VersionMismatch {
            expected: "0.1.0".into(),
            actual: "0.2.0".into(),
        };
        assert_eq!(
            vm.to_string(),
            "version mismatch: expected 0.1.0, got 0.2.0"
        );
    }
}
