//! 2D camera transforms (position, offset, rotation, zoom).

/// 2D orthographic camera mirroring raylib's `Camera2D` ergonomics.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Camera2D {
    pub target: (f32, f32),
    pub offset: (f32, f32),
    pub rotation_deg: f32,
    pub zoom: f32,
}

impl Default for Camera2D {
    fn default() -> Self {
        Self {
            target: (0.0, 0.0),
            offset: (0.0, 0.0),
            rotation_deg: 0.0,
            zoom: 1.0,
        }
    }
}

impl Camera2D {
    /// Converts a world-space point into screen-space coordinates.
    pub fn world_to_screen(&self, wx: f32, wy: f32) -> (f32, f32) {
        let dx = wx - self.target.0;
        let dy = wy - self.target.1;
        let rad = self.rotation_deg.to_radians();
        let (sin, cos) = rad.sin_cos();
        let rx = dx * cos - dy * sin;
        let ry = dx * sin + dy * cos;
        (
            rx * self.zoom + self.offset.0,
            ry * self.zoom + self.offset.1,
        )
    }

    /// Converts a screen-space point into world-space coordinates.
    pub fn screen_to_world(&self, sx: f32, sy: f32) -> (f32, f32) {
        let inv_zoom = if self.zoom.abs() > 1e-6 {
            1.0 / self.zoom
        } else {
            1.0
        };
        let dx = (sx - self.offset.0) * inv_zoom;
        let dy = (sy - self.offset.1) * inv_zoom;
        let rad = (-self.rotation_deg).to_radians();
        let (sin, cos) = rad.sin_cos();
        let rx = dx * cos - dy * sin;
        let ry = dx * sin + dy * cos;
        (rx + self.target.0, ry + self.target.1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn world_screen_roundtrip_with_rotation_and_zoom() {
        let cam = Camera2D {
            target: (100.0, 50.0),
            offset: (640.0, 360.0),
            rotation_deg: 35.0,
            zoom: 2.0,
        };
        let (sx, sy) = cam.world_to_screen(120.0, 80.0);
        let (wx, wy) = cam.screen_to_world(sx, sy);
        assert!((wx - 120.0).abs() < 1e-4);
        assert!((wy - 80.0).abs() < 1e-4);
    }
}
