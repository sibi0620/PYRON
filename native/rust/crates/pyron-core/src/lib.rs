//! PYRON core native runtime foundations.

pub mod batch;
pub mod config;
pub mod engine;
pub mod error;
pub mod events;
pub mod handle;
pub mod lifecycle;
pub mod timing;

pub use config::EngineConfig;
pub use engine::Engine;
pub use error::{PyronError, PyronResult};
pub use events::{EngineEvent, EventQueue};
pub use handle::{HandleArena, ResourceHandle};
pub use lifecycle::LifecycleState;
pub use timing::{FrameStep, FrameTimer};

/// Native binding ABI version for compatibility checks with the Python package.
pub const NATIVE_ABI_VERSION: u32 = 1;

/// Returns the semantic version of the native PYRON engine crate.
pub fn engine_version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}

/// Returns the native binding ABI version number.
pub const fn native_abi_version() -> u32 {
    NATIVE_ABI_VERSION
}

/// Validates that a Python package version matches the compiled native engine's major.minor.
pub fn check_version_compatibility(python_version: &str) -> PyronResult<()> {
    let native = engine_version();
    let py_parts: Vec<&str> = python_version.split('.').collect();
    let nat_parts: Vec<&str> = native.split('.').collect();
    if py_parts.len() < 2 || nat_parts.len() < 2 || py_parts[..2] != nat_parts[..2] {
        return Err(PyronError::VersionMismatch {
            expected: native.to_string(),
            actual: python_version.to_string(),
        });
    }
    Ok(())
}

/// Static diagnostic description of the compiled native backend.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BackendInfo {
    pub engine_version: &'static str,
    pub abi_version: u32,
    pub target_arch: &'static str,
    pub target_os: &'static str,
    pub profile: &'static str,
}

/// Collects compile-time backend metadata.
pub fn backend_info() -> BackendInfo {
    BackendInfo {
        engine_version: engine_version(),
        abi_version: native_abi_version(),
        target_arch: std::env::consts::ARCH,
        target_os: std::env::consts::OS,
        profile: if cfg!(debug_assertions) {
            "debug"
        } else {
            "release"
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn version_is_non_empty() {
        assert!(!engine_version().is_empty());
        assert_eq!(engine_version(), env!("CARGO_PKG_VERSION"));
    }

    #[test]
    fn version_compatibility_checks_major_minor() {
        assert!(check_version_compatibility(env!("CARGO_PKG_VERSION")).is_ok());
        assert!(check_version_compatibility("0.1.99").is_ok());
        assert!(matches!(
            check_version_compatibility("0.2.0"),
            Err(PyronError::VersionMismatch { .. })
        ));
    }

    #[test]
    fn backend_info_reports_valid_fields() {
        let info = backend_info();
        assert_eq!(info.engine_version, engine_version());
        assert_eq!(info.abi_version, NATIVE_ABI_VERSION);
        assert!(!info.target_arch.is_empty());
        assert!(!info.target_os.is_empty());
        assert!(info.profile == "debug" || info.profile == "release");
    }
}
