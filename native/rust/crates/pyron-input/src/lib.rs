//! Keyboard, mouse, scroll, and action-mapping state for PYRON.

use std::collections::{HashMap, HashSet};

/// Tracks per-frame input state transitions (`down`, `pressed`, `released`).
#[derive(Debug, Default)]
pub struct InputState {
    keys_down: HashSet<u32>,
    keys_pressed: HashSet<u32>,
    keys_released: HashSet<u32>,
    mouse_down: HashSet<u32>,
    mouse_pressed: HashSet<u32>,
    mouse_released: HashSet<u32>,
    mouse_pos: (f32, f32),
    scroll_delta: (f32, f32),
    action_bindings: HashMap<String, Vec<u32>>,
}

impl InputState {
    pub fn new() -> Self {
        Self::default()
    }

    /// Clears single-frame edge states (`pressed`, `released`, `scroll_delta`).
    pub fn begin_frame(&mut self) {
        self.keys_pressed.clear();
        self.keys_released.clear();
        self.mouse_pressed.clear();
        self.mouse_released.clear();
        self.scroll_delta = (0.0, 0.0);
    }

    pub fn set_key(&mut self, key: u32, is_down: bool) {
        if is_down {
            if self.keys_down.insert(key) {
                self.keys_pressed.insert(key);
            }
        } else if self.keys_down.remove(&key) {
            self.keys_released.insert(key);
        }
    }

    pub fn is_key_down(&self, key: u32) -> bool {
        self.keys_down.contains(&key)
    }

    pub fn is_key_pressed(&self, key: u32) -> bool {
        self.keys_pressed.contains(&key)
    }

    pub fn is_key_released(&self, key: u32) -> bool {
        self.keys_released.contains(&key)
    }

    pub fn set_mouse_button(&mut self, button: u32, is_down: bool) {
        if is_down {
            if self.mouse_down.insert(button) {
                self.mouse_pressed.insert(button);
            }
        } else if self.mouse_down.remove(&button) {
            self.mouse_released.insert(button);
        }
    }

    pub fn is_mouse_button_down(&self, button: u32) -> bool {
        self.mouse_down.contains(&button)
    }

    pub fn is_mouse_button_pressed(&self, button: u32) -> bool {
        self.mouse_pressed.contains(&button)
    }

    pub fn is_mouse_button_released(&self, button: u32) -> bool {
        self.mouse_released.contains(&button)
    }

    pub fn set_mouse_position(&mut self, x: f32, y: f32) {
        self.mouse_pos = (x, y);
    }

    pub fn mouse_position(&self) -> (f32, f32) {
        self.mouse_pos
    }

    pub fn add_scroll(&mut self, dx: f32, dy: f32) {
        self.scroll_delta.0 += dx;
        self.scroll_delta.1 += dy;
    }

    pub fn scroll_delta(&self) -> (f32, f32) {
        self.scroll_delta
    }

    /// Maps a logical action name (e.g. `"jump"`) to one or more key codes.
    pub fn bind_action(&mut self, action: String, keys: Vec<u32>) {
        self.action_bindings.insert(action, keys);
    }

    pub fn is_action_down(&self, action: &str) -> bool {
        self.action_bindings
            .get(action)
            .is_some_and(|keys| keys.iter().any(|k| self.is_key_down(*k)))
    }

    pub fn is_action_pressed(&self, action: &str) -> bool {
        self.action_bindings
            .get(action)
            .is_some_and(|keys| keys.iter().any(|k| self.is_key_pressed(*k)))
    }

    pub fn clear(&mut self) {
        self.keys_down.clear();
        self.keys_pressed.clear();
        self.keys_released.clear();
        self.mouse_down.clear();
        self.mouse_pressed.clear();
        self.mouse_released.clear();
        self.mouse_pos = (0.0, 0.0);
        self.scroll_delta = (0.0, 0.0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tracks_key_edges_and_actions() {
        let mut input = InputState::new();
        const KEY_SPACE: u32 = 32;
        input.bind_action("jump".into(), vec![KEY_SPACE]);

        input.set_key(KEY_SPACE, true);
        assert!(input.is_key_down(KEY_SPACE));
        assert!(input.is_key_pressed(KEY_SPACE));
        assert!(!input.is_key_released(KEY_SPACE));
        assert!(input.is_action_pressed("jump"));

        // Next frame: still held, no longer newly pressed
        input.begin_frame();
        assert!(input.is_key_down(KEY_SPACE));
        assert!(!input.is_key_pressed(KEY_SPACE));
        assert!(input.is_action_down("jump"));

        // Release
        input.set_key(KEY_SPACE, false);
        assert!(!input.is_key_down(KEY_SPACE));
        assert!(input.is_key_released(KEY_SPACE));

        input.begin_frame();
        assert!(!input.is_key_released(KEY_SPACE));
    }

    #[test]
    fn tracks_mouse_and_scroll() {
        let mut input = InputState::new();
        input.set_mouse_position(320.0, 240.0);
        assert_eq!(input.mouse_position(), (320.0, 240.0));

        input.set_mouse_button(0, true);
        assert!(input.is_mouse_button_down(0));
        assert!(input.is_mouse_button_pressed(0));

        input.add_scroll(0.0, 1.5);
        assert_eq!(input.scroll_delta(), (0.0, 1.5));

        input.begin_frame();
        assert_eq!(input.scroll_delta(), (0.0, 0.0));
        assert!(!input.is_mouse_button_pressed(0));
        assert!(input.is_mouse_button_down(0));
    }
}
