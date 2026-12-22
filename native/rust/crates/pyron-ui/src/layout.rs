//! UI layout rectangles, hit-testing, and nested stack containers.

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct UiRect {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

impl UiRect {
    pub fn new(x: f32, y: f32, width: f32, height: f32) -> Self {
        Self {
            x,
            y,
            width,
            height,
        }
    }

    pub fn contains(&self, px: f32, py: f32) -> bool {
        px >= self.x && px <= self.x + self.width && py >= self.y && py <= self.y + self.height
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LayoutDirection {
    Vertical,
    Horizontal,
}

#[derive(Debug, Clone, Copy)]
pub struct LayoutContainer {
    pub bounds: UiRect,
    pub cursor_x: f32,
    pub cursor_y: f32,
    pub direction: LayoutDirection,
    pub padding: f32,
    pub spacing: f32,
}

impl LayoutContainer {
    pub fn new(bounds: UiRect, direction: LayoutDirection, padding: f32, spacing: f32) -> Self {
        Self {
            bounds,
            cursor_x: bounds.x + padding,
            cursor_y: bounds.y + padding,
            direction,
            padding,
            spacing,
        }
    }

    pub fn allocate(&mut self, width: f32, height: f32) -> UiRect {
        let max_w = (self.bounds.width - self.padding * 2.0).max(1.0);
        let w = width.min(max_w);
        let rect = UiRect::new(self.cursor_x, self.cursor_y, w, height);
        match self.direction {
            LayoutDirection::Vertical => self.cursor_y += height + self.spacing,
            LayoutDirection::Horizontal => self.cursor_x += w + self.spacing,
        }
        rect
    }
}
