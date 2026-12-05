use collections::bitmap::Bitmap;

use crate::config::VirtioInputEvent;

/// Holds a keyboard input state
pub struct KeyState {
    key_down: Bitmap<[u64; 4]>,
}

impl KeyState {
    /// Blank state (all keys are up)
    pub const fn new() -> Self {
        KeyState {
            key_down: Bitmap::new([0; 4], 255),
        }
    }
    pub fn record_key(&mut self, event: VirtioInputEvent) {
        let code = event.code as usize;
        if event.value == 1 {
            self.key_down.set_used(code);
        } else {
            self.key_down.set_free(code);
        }
    }
    pub fn get_key_down(&self, key: u16) -> bool {
        self.key_down.is_used(key as usize)
    }
}

impl Default for KeyState {
    fn default() -> Self {
        Self::new()
    }
}

pub struct MouseState {
    x: u32,
    y: u32,
    /// TODO: Find out how many keycodes there actually are on a mouse
    mouse_down: [bool; 81],
}
impl MouseState {
    pub fn new() -> Self {
        MouseState {
            x: 0,
            y: 0,
            mouse_down: [false; 81],
        }
    }
}

impl Default for MouseState {
    fn default() -> Self {
        Self::new()
    }
}
