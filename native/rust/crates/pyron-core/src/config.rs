//! Engine and application configuration types.

use crate::error::{PyronError, PyronResult};

/// Configuration for initializing a PYRON engine instance.
#[derive(Debug, Clone, PartialEq)]
pub struct EngineConfig {
    pub title: String,
    pub width: u32,
    pub height: u32,
    pub vsync: bool,
    pub fixed_timestep: f64,
    pub max_delta_time: f64,
    pub target_fps: Option<u32>,
}

impl Default for EngineConfig {
    fn default() -> Self {
        Self {
            title: "PYRON".to_string(),
            width: 1280,
            height: 720,
            vsync: true,
            fixed_timestep: 1.0 / 60.0,
            max_delta_time: 0.25,
            target_fps: None,
        }
    }
}

impl EngineConfig {
    /// Validates configuration invariants before creating the runtime.
    pub fn validate(&self) -> PyronResult<()> {
        if self.title.trim().is_empty() {
            return Err(PyronError::InvalidArgument(
                "window title must not be empty".into(),
            ));
        }
        if self.width == 0 || self.height == 0 {
            return Err(PyronError::InvalidArgument(
                "window dimensions must be greater than zero".into(),
            ));
        }
        if !self.fixed_timestep.is_finite() || self.fixed_timestep <= 0.0 {
            return Err(PyronError::InvalidArgument(
                "fixed_timestep must be a positive finite number".into(),
            ));
        }
        if !self.max_delta_time.is_finite() || self.max_delta_time <= 0.0 {
            return Err(PyronError::InvalidArgument(
                "max_delta_time must be a positive finite number".into(),
            ));
        }
        if let Some(fps) = self.target_fps {
            if fps == 0 {
                return Err(PyronError::InvalidArgument(
                    "target_fps must be greater than zero when specified".into(),
                ));
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_config_is_valid() {
        assert!(EngineConfig::default().validate().is_ok());
    }

    #[test]
    fn rejects_invalid_dimensions_and_timestep() {
        let cfg = EngineConfig {
            width: 0,
            ..Default::default()
        };
        assert!(matches!(
            cfg.validate(),
            Err(PyronError::InvalidArgument(_))
        ));

        let bad_dt = EngineConfig {
            fixed_timestep: -0.01,
            ..Default::default()
        };
        assert!(matches!(
            bad_dt.validate(),
            Err(PyronError::InvalidArgument(_))
        ));
    }
}
