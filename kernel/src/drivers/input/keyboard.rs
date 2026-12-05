use core::default;

use alloc::{collections::VecDeque, vec::Vec};
use input::{config::VirtioInputEvent, device::KeyboardDevice, state::KeyState};

#[derive(Clone, Debug, Default)]
pub struct GlobalKeyboard {
    state: KeyState,
    event_buffer: VecDeque<VirtioInputEvent>,
}

impl GlobalKeyboard {
    pub const fn new() -> Self {
        GlobalKeyboard {
            state: KeyState::new(),
            event_buffer: VecDeque::with_capacity(64),
        }
    }
    pub fn buffer_event(&mut self, event: VirtioInputEvent) {
        self.event_buffer.push(event);
    }
    /// Reads the buffer and consumes the last event, updating the keystate.
    pub fn consume_buffer(&mut self) {
        while let Some(ev) = self.event_buffer.pop() {
            self.state.record_key(*event);
        }
    }
}

impl KeyboardDevice for GlobalKeyboard {
    fn keycode_down(&self, keycode: u16) -> bool {
        self.state.get_key_down(keycode)
    }

    fn keycode_pressed(&self, keycode: u16) -> bool {
        self.event_buffer
            .iter()
            .any(|evt| evt.code == keycode && evt.value == 1) // 1: pressed code
    }

    fn keycode_released(&self, keycode: u16) -> bool {
        self.event_buffer
            .iter()
            .any(|evt| evt.code == keycode && evt.value == 0) // 0: release code
    }
}
