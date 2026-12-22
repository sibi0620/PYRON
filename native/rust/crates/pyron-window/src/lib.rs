//! Window descriptor and state management for PYRON.
//!
//! Native OS window handles (`winit`) attach during Phase 5 alongside Vulkan surface creation.

use pyron_core::{PyronError, PyronResult};

/// Configuration used to initialize a PYRON window.
#[derive(Debug, Clone, PartialEq)]
pub struct WindowConfig {
    pub title: String,
    pub width: u32,
    pub height: u32,
    pub fullscreen: bool,
    pub resizable: bool,
    pub vsync: bool,
    pub scale_factor: f64,
    pub position: Option<(i32, i32)>,
}

impl Default for WindowConfig {
    fn default() -> Self {
        Self {
            title: "PYRON".to_string(),
            width: 1280,
            height: 720,
            fullscreen: false,
            resizable: true,
            vsync: true,
            scale_factor: 1.0,
            position: None,
        }
    }
}

impl WindowConfig {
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
        if !self.scale_factor.is_finite() || self.scale_factor <= 0.0 {
            return Err(PyronError::InvalidArgument(
                "scale_factor must be a positive finite number".into(),
            ));
        }
        Ok(())
    }
}

/// Platform-independent window state tracked on the main thread.
#[derive(Debug, Clone)]
pub struct WindowState {
    config: WindowConfig,
    is_open: bool,
}

impl WindowState {
    pub fn new(config: WindowConfig) -> PyronResult<Self> {
        config.validate()?;
        Ok(Self {
            config,
            is_open: true,
        })
    }

    pub fn title(&self) -> &str {
        &self.config.title
    }

    pub fn set_title(&mut self, title: String) -> PyronResult<()> {
        if title.trim().is_empty() {
            return Err(PyronError::InvalidArgument(
                "window title must not be empty".into(),
            ));
        }
        self.config.title = title;
        Ok(())
    }

    pub fn size(&self) -> (u32, u32) {
        (self.config.width, self.config.height)
    }

    pub fn physical_size(&self) -> (u32, u32) {
        let w = (f64::from(self.config.width) * self.config.scale_factor).round() as u32;
        let h = (f64::from(self.config.height) * self.config.scale_factor).round() as u32;
        (w.max(1), h.max(1))
    }

    pub fn resize(&mut self, width: u32, height: u32) -> PyronResult<()> {
        if width == 0 || height == 0 {
            return Err(PyronError::InvalidArgument(
                "window dimensions must be greater than zero".into(),
            ));
        }
        self.config.width = width;
        self.config.height = height;
        Ok(())
    }

    pub fn is_fullscreen(&self) -> bool {
        self.config.fullscreen
    }

    pub fn set_fullscreen(&mut self, fullscreen: bool) {
        self.config.fullscreen = fullscreen;
    }

    pub fn is_vsync(&self) -> bool {
        self.config.vsync
    }

    pub fn set_vsync(&mut self, vsync: bool) {
        self.config.vsync = vsync;
    }

    pub fn scale_factor(&self) -> f64 {
        self.config.scale_factor
    }

    pub fn set_scale_factor(&mut self, scale_factor: f64) -> PyronResult<()> {
        if !scale_factor.is_finite() || scale_factor <= 0.0 {
            return Err(PyronError::InvalidArgument(
                "scale_factor must be a positive finite number".into(),
            ));
        }
        self.config.scale_factor = scale_factor;
        Ok(())
    }

    pub fn position(&self) -> Option<(i32, i32)> {
        self.config.position
    }

    pub fn set_position(&mut self, x: i32, y: i32) {
        self.config.position = Some((x, y));
    }

    pub fn is_open(&self) -> bool {
        self.is_open
    }

    pub fn close(&mut self) {
        self.is_open = false;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn window_state_resize_hidpi_and_close() {
        let mut win = WindowState::new(WindowConfig::default()).unwrap();
        assert!(win.is_open());
        assert_eq!(win.size(), (1280, 720));

        win.set_scale_factor(1.5).unwrap();
        assert_eq!(win.physical_size(), (1920, 1080));

        win.resize(800, 600).unwrap();
        assert_eq!(win.size(), (800, 600));

        win.set_position(100, 200);
        assert_eq!(win.position(), Some((100, 200)));

        win.set_fullscreen(true);
        assert!(win.is_fullscreen());

        win.set_title("Game".into()).unwrap();
        assert_eq!(win.title(), "Game");

        win.close();
        assert!(!win.is_open());
    }

    #[test]
    fn rejects_invalid_scale_factor() {
        let mut win = WindowState::new(WindowConfig::default()).unwrap();
        assert!(win.set_scale_factor(0.0).is_err());
        assert!(win.resize(0, 720).is_err());
    }
}
