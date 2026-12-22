//! UI themes and widget styling tokens.

use pyron_2d::Color;

#[derive(Debug, Clone, PartialEq)]
pub struct UiTheme {
    pub name: String,
    pub panel_bg: Color,
    pub border: Color,
    pub text: Color,
    pub widget_bg: Color,
    pub widget_hover: Color,
    pub widget_active: Color,
    pub accent: Color,
    pub padding: f32,
    pub spacing: f32,
    pub border_radius: f32,
    pub font_size: f32,
}

impl UiTheme {
    pub fn dark() -> Self {
        Self {
            name: "dark".into(),
            panel_bg: Color::from_rgba8(28, 30, 38, 240),
            border: Color::from_rgba8(70, 76, 94, 255),
            text: Color::from_rgba8(235, 238, 245, 255),
            widget_bg: Color::from_rgba8(48, 52, 66, 255),
            widget_hover: Color::from_rgba8(66, 72, 92, 255),
            widget_active: Color::from_rgba8(84, 120, 210, 255),
            accent: Color::from_rgba8(84, 148, 255, 255),
            padding: 12.0,
            spacing: 8.0,
            border_radius: 6.0,
            font_size: 16.0,
        }
    }

    pub fn light() -> Self {
        Self {
            name: "light".into(),
            panel_bg: Color::from_rgba8(242, 244, 248, 245),
            border: Color::from_rgba8(190, 196, 208, 255),
            text: Color::from_rgba8(24, 28, 36, 255),
            widget_bg: Color::from_rgba8(224, 228, 236, 255),
            widget_hover: Color::from_rgba8(204, 212, 226, 255),
            widget_active: Color::from_rgba8(54, 112, 220, 255),
            accent: Color::from_rgba8(54, 112, 220, 255),
            padding: 12.0,
            spacing: 8.0,
            border_radius: 6.0,
            font_size: 16.0,
        }
    }
}
