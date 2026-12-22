//! 3D draw-command batch recorder used inside `begin_3d(camera)`.

use pyron_2d::Color;

use crate::camera::Camera3D;

#[derive(Debug, Clone, PartialEq)]
pub enum DrawCommand3D {
    Cube {
        position: [f32; 3],
        size: [f32; 3],
        color: Color,
    },
    Grid {
        slices: u32,
        spacing: f32,
    },
}

#[derive(Debug, Default)]
pub struct DrawBatch3D {
    active_camera: Option<Camera3D>,
    commands: Vec<DrawCommand3D>,
}

impl DrawBatch3D {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn begin(&mut self, camera: Camera3D) {
        self.active_camera = Some(camera);
        self.commands.clear();
    }

    pub fn end(&mut self) {
        self.active_camera = None;
    }

    pub fn active_camera(&self) -> Option<&Camera3D> {
        self.active_camera.as_ref()
    }

    pub fn push(&mut self, command: DrawCommand3D) {
        self.commands.push(command);
    }

    pub fn commands(&self) -> &[DrawCommand3D] {
        &self.commands
    }

    pub fn len(&self) -> usize {
        self.commands.len()
    }

    pub fn is_empty(&self) -> bool {
        self.commands.is_empty()
    }
}
