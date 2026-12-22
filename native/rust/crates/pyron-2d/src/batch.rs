//! Batched 2D draw command list with layer sorting and clear color tracking.

use crate::color::Color;

/// High-level 2D primitive draw command recorded before GPU submission.
#[derive(Debug, Clone, PartialEq)]
pub enum DrawCommand2D {
    Line {
        x1: f32,
        y1: f32,
        x2: f32,
        y2: f32,
        thickness: f32,
        color: Color,
    },
    Rectangle {
        x: f32,
        y: f32,
        width: f32,
        height: f32,
        color: Color,
    },
    Circle {
        cx: f32,
        cy: f32,
        radius: f32,
        color: Color,
    },
    Triangle {
        p1: (f32, f32),
        p2: (f32, f32),
        p3: (f32, f32),
        color: Color,
    },
    Text {
        text: String,
        x: f32,
        y: f32,
        font_size: f32,
        color: Color,
    },
}

/// Ordered entry inside a `DrawBatch2D`.
#[derive(Debug, Clone, PartialEq)]
pub struct LayeredCommand {
    pub layer: i32,
    pub order: u64,
    pub command: DrawCommand2D,
}

/// Accumulates 2D draw commands per frame for batched native rendering.
#[derive(Debug, Default)]
pub struct DrawBatch2D {
    clear_color: Option<Color>,
    commands: Vec<LayeredCommand>,
    next_order: u64,
}

impl DrawBatch2D {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn begin_frame(&mut self) {
        self.clear_color = None;
        self.commands.clear();
        self.next_order = 0;
    }

    pub fn set_clear_color(&mut self, color: Color) {
        self.clear_color = Some(color);
    }

    pub fn clear_color(&self) -> Option<Color> {
        self.clear_color
    }

    pub fn push(&mut self, layer: i32, command: DrawCommand2D) {
        let order = self.next_order;
        self.next_order += 1;
        self.commands.push(LayeredCommand {
            layer,
            order,
            command,
        });
    }

    pub fn sort_by_layer(&mut self) {
        self.commands
            .sort_by_key(|entry| (entry.layer, entry.order));
    }

    pub fn commands(&self) -> &[LayeredCommand] {
        &self.commands
    }

    pub fn len(&self) -> usize {
        self.commands.len()
    }

    pub fn is_empty(&self) -> bool {
        self.commands.is_empty()
    }

    /// Estimates the number of vertices required to tessellate all queued primitives.
    pub fn estimated_vertex_count(&self) -> usize {
        self.commands
            .iter()
            .map(|entry| match &entry.command {
                DrawCommand2D::Line { .. } => 6,
                DrawCommand2D::Rectangle { .. } => 6,
                DrawCommand2D::Triangle { .. } => 3,
                DrawCommand2D::Circle { .. } => 32 * 3,
                DrawCommand2D::Text { text, .. } => text.chars().count() * 6,
            })
            .sum()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn layer_sorting_preserves_submission_order_within_layer() {
        let mut batch = DrawBatch2D::new();
        let red = Color::from_rgba8(255, 0, 0, 255);
        batch.set_clear_color(Color::from_rgba8(30, 30, 30, 255));
        batch.push(
            2,
            DrawCommand2D::Rectangle {
                x: 0.0,
                y: 0.0,
                width: 10.0,
                height: 10.0,
                color: red,
            },
        );
        batch.push(
            0,
            DrawCommand2D::Circle {
                cx: 5.0,
                cy: 5.0,
                radius: 4.0,
                color: red,
            },
        );
        batch.push(
            2,
            DrawCommand2D::Line {
                x1: 0.0,
                y1: 0.0,
                x2: 1.0,
                y2: 1.0,
                thickness: 1.0,
                color: red,
            },
        );

        batch.sort_by_layer();
        assert_eq!(batch.len(), 3);
        assert_eq!(batch.commands()[0].layer, 0);
        assert_eq!(batch.commands()[1].layer, 2);
        assert!(matches!(
            batch.commands()[1].command,
            DrawCommand2D::Rectangle { .. }
        ));
        assert!(batch.estimated_vertex_count() > 0);
    }
}
