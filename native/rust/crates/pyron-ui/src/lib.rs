//! PYRON immediate-mode UI context, widgets, input consumption, and draw-command output.

pub mod layout;
pub mod style;

pub use layout::{LayoutContainer, LayoutDirection, UiRect};
pub use style::UiTheme;

use pyron_2d::Color;

/// Per-frame pointer/input snapshot fed into `UiContext`.
#[derive(Debug, Clone, Copy, Default)]
pub struct UiInput {
    pub mouse_x: f32,
    pub mouse_y: f32,
    pub mouse_down: bool,
    pub mouse_pressed: bool,
    pub scroll_y: f32,
}

/// GPU-ready UI draw command emitted by `UiContext` (batched by renderer).
#[derive(Debug, Clone, PartialEq)]
pub enum UiDrawCmd {
    Rect {
        rect: UiRect,
        color: Color,
        radius: f32,
    },
    Border {
        rect: UiRect,
        color: Color,
        radius: f32,
    },
    Text {
        text: String,
        x: f32,
        y: f32,
        size: f32,
        color: Color,
    },
}

/// Immediate-mode UI context supporting nested layouts, themes, and input consumption.
#[derive(Debug)]
pub struct UiContext {
    theme: UiTheme,
    input: UiInput,
    stack: Vec<LayoutContainer>,
    commands: Vec<UiDrawCmd>,
    want_capture_mouse: bool,
}

impl Default for UiContext {
    fn default() -> Self {
        Self::new(UiTheme::dark())
    }
}

impl UiContext {
    pub fn new(theme: UiTheme) -> Self {
        Self {
            theme,
            input: UiInput::default(),
            stack: Vec::new(),
            commands: Vec::new(),
            want_capture_mouse: false,
        }
    }

    pub fn set_theme(&mut self, theme: UiTheme) {
        self.theme = theme;
    }

    pub fn theme_name(&self) -> &str {
        &self.theme.name
    }

    pub fn begin(&mut self, input: UiInput) {
        self.input = input;
        self.stack.clear();
        self.commands.clear();
        self.want_capture_mouse = false;
    }

    pub fn end(&mut self) -> usize {
        self.stack.clear();
        self.commands.len()
    }

    pub fn want_capture_mouse(&self) -> bool {
        self.want_capture_mouse
    }

    pub fn commands(&self) -> &[UiDrawCmd] {
        &self.commands
    }

    pub fn push_panel(&mut self, x: f32, y: f32, width: f32, height: f32, horizontal: bool) {
        let rect = UiRect::new(x, y, width, height);
        if rect.contains(self.input.mouse_x, self.input.mouse_y) {
            self.want_capture_mouse = true;
        }
        self.commands.push(UiDrawCmd::Rect {
            rect,
            color: self.theme.panel_bg,
            radius: self.theme.border_radius,
        });
        self.commands.push(UiDrawCmd::Border {
            rect,
            color: self.theme.border,
            radius: self.theme.border_radius,
        });
        let dir = if horizontal {
            LayoutDirection::Horizontal
        } else {
            LayoutDirection::Vertical
        };
        self.stack.push(LayoutContainer::new(
            rect,
            dir,
            self.theme.padding,
            self.theme.spacing,
        ));
    }

    pub fn pop_panel(&mut self) {
        self.stack.pop();
    }

    fn alloc_widget(&mut self, width: f32, height: f32) -> UiRect {
        if let Some(container) = self.stack.last_mut() {
            container.allocate(width, height)
        } else {
            UiRect::new(0.0, 0.0, width, height)
        }
    }

    pub fn label(&mut self, text: &str) {
        let rect = self.alloc_widget(240.0, self.theme.font_size + 6.0);
        self.commands.push(UiDrawCmd::Text {
            text: text.to_string(),
            x: rect.x,
            y: rect.y,
            size: self.theme.font_size,
            color: self.theme.text,
        });
    }

    /// Draws a clickable button; returns `true` on click and marks mouse captured.
    pub fn button(&mut self, label: &str, width: f32, height: f32) -> bool {
        let rect = self.alloc_widget(width, height);
        let hovered = rect.contains(self.input.mouse_x, self.input.mouse_y);
        if hovered {
            self.want_capture_mouse = true;
        }
        let clicked = hovered && self.input.mouse_pressed;
        let bg = if hovered && self.input.mouse_down {
            self.theme.widget_active
        } else if hovered {
            self.theme.widget_hover
        } else {
            self.theme.widget_bg
        };
        self.commands.push(UiDrawCmd::Rect {
            rect,
            color: bg,
            radius: self.theme.border_radius,
        });
        self.commands.push(UiDrawCmd::Text {
            text: label.to_string(),
            x: rect.x + 10.0,
            y: rect.y + (height - self.theme.font_size) * 0.5,
            size: self.theme.font_size,
            color: self.theme.text,
        });
        clicked
    }

    /// Draws a toggleable checkbox and returns its updated boolean state.
    pub fn checkbox(&mut self, label: &str, checked: bool) -> bool {
        let rect = self.alloc_widget(220.0, 24.0);
        let hovered = rect.contains(self.input.mouse_x, self.input.mouse_y);
        if hovered {
            self.want_capture_mouse = true;
        }
        let new_state = if hovered && self.input.mouse_pressed {
            !checked
        } else {
            checked
        };
        let box_rect = UiRect::new(rect.x, rect.y + 3.0, 18.0, 18.0);
        let box_color = if new_state {
            self.theme.accent
        } else {
            self.theme.widget_bg
        };
        self.commands.push(UiDrawCmd::Rect {
            rect: box_rect,
            color: box_color,
            radius: 3.0,
        });
        self.commands.push(UiDrawCmd::Text {
            text: label.to_string(),
            x: rect.x + 26.0,
            y: rect.y + 3.0,
            size: self.theme.font_size,
            color: self.theme.text,
        });
        new_state
    }

    /// Draws a horizontal slider and returns its updated clamped value.
    pub fn slider(&mut self, label: &str, value: f32, min: f32, max: f32, width: f32) -> f32 {
        let rect = self.alloc_widget(width, 28.0);
        let hovered = rect.contains(self.input.mouse_x, self.input.mouse_y);
        if hovered {
            self.want_capture_mouse = true;
        }
        let span = (max - min).max(1e-6);
        let updated = if hovered && self.input.mouse_down {
            let t = ((self.input.mouse_x - rect.x) / rect.width.max(1.0)).clamp(0.0, 1.0);
            min + t * span
        } else {
            value.clamp(min, max)
        };
        let frac = ((updated - min) / span).clamp(0.0, 1.0);
        self.commands.push(UiDrawCmd::Rect {
            rect,
            color: self.theme.widget_bg,
            radius: 4.0,
        });
        self.commands.push(UiDrawCmd::Rect {
            rect: UiRect::new(rect.x, rect.y, rect.width * frac, rect.height),
            color: self.theme.accent,
            radius: 4.0,
        });
        self.commands.push(UiDrawCmd::Text {
            text: format!("{label}: {updated:.2}"),
            x: rect.x + 8.0,
            y: rect.y + 5.0,
            size: self.theme.font_size - 2.0,
            color: self.theme.text,
        });
        updated
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn button_click_checkbox_toggle_and_slider_drag() {
        let mut ui = UiContext::new(UiTheme::dark());
        ui.begin(UiInput {
            mouse_x: 30.0,
            mouse_y: 55.0,
            mouse_down: true,
            mouse_pressed: true,
            scroll_y: 0.0,
        });
        ui.push_panel(0.0, 0.0, 400.0, 300.0, false);
        ui.label("Welcome to PYRON");
        let clicked = ui.button("Start", 140.0, 32.0);
        let toggled = ui.checkbox("Fullscreen", false);
        let vol = ui.slider("Volume", 0.5, 0.0, 1.0, 200.0);
        ui.pop_panel();
        let cmd_count = ui.end();

        assert!(clicked);
        assert!(!toggled);
        assert!(ui.want_capture_mouse());
        assert!(cmd_count >= 7);
        assert!((0.0..=1.0).contains(&vol));
    }
}
