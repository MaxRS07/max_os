use crate::types::cell::TextStyle;

#[derive(Clone, Copy, Default)]
pub struct Cursor {
    /// cell horizontal position in grid
    pub x: usize,
    /// Cell vertical position in grid
    pub y: usize,
    /// Should cursor be rendered
    pub visible: bool,
    /// Current text style to be applied to new cells
    pub style: TextStyle,
}

impl Cursor {
    pub fn set_pos(&mut self, x: usize, y: usize) {
        self.x = x;
        self.y = y;
    }
}
