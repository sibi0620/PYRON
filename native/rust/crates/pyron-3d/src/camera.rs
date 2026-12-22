//! 3D perspective/orthographic camera backed by `glam`.

use glam::{Mat4, Vec3};

/// Projection mode for `Camera3D`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Projection3D {
    Perspective,
    Orthographic,
}

/// 3D camera using right-handed coordinates (`+Y` up).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Camera3D {
    pub position: [f32; 3],
    pub target: [f32; 3],
    pub up: [f32; 3],
    pub fovy_deg: f32,
    pub aspect: f32,
    pub near: f32,
    pub far: f32,
    pub projection: Projection3D,
}

impl Default for Camera3D {
    fn default() -> Self {
        Self {
            position: [5.0, 5.0, 5.0],
            target: [0.0, 0.0, 0.0],
            up: [0.0, 1.0, 0.0],
            fovy_deg: 60.0,
            aspect: 16.0 / 9.0,
            near: 0.1,
            far: 1000.0,
            projection: Projection3D::Perspective,
        }
    }
}

impl Camera3D {
    pub fn view_matrix(&self) -> Mat4 {
        Mat4::look_at_rh(
            Vec3::from_array(self.position),
            Vec3::from_array(self.target),
            Vec3::from_array(self.up),
        )
    }

    pub fn projection_matrix(&self) -> Mat4 {
        match self.projection {
            Projection3D::Perspective => {
                Mat4::perspective_rh(self.fovy_deg.to_radians(), self.aspect, self.near, self.far)
            }
            Projection3D::Orthographic => {
                let half_h = self.fovy_deg * 0.1;
                let half_w = half_h * self.aspect;
                Mat4::orthographic_rh(-half_w, half_w, -half_h, half_h, self.near, self.far)
            }
        }
    }

    pub fn view_projection_matrix(&self) -> Mat4 {
        self.projection_matrix() * self.view_matrix()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn view_and_projection_matrices_are_finite() {
        let cam = Camera3D::default();
        let vp = cam.view_projection_matrix();
        assert!(vp.to_cols_array().iter().all(|v| v.is_finite()));
    }
}
