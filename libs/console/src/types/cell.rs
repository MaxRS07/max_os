use crate::types::ansi::Ansi16;

/// Represents a single character to be displayed in the console
#[derive(Clone, Copy, Debug)]
pub struct Cell {
    pub char: char,
    pub style: TextStyle,
    pub bg: Option<Ansi16>,
}

impl Default for Cell {
    fn default() -> Self {
        Self {
            char: char::default(),
            style: TextStyle::default(),
            bg: None,
        }
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct TextStyle {
    pub color: Option<Ansi16>,
    pub attrs: Attributes,
}

/// Formatting bitflags for the cell font
#[derive(Clone, Copy, Debug)]
pub struct Attributes(u8);

impl Attributes {
    pub const BOLD: u8 = 1;
    pub const UNDERLINE: u8 = 2;
    pub const INVERSE: u8 = 4;

    pub fn is_bold(&self) -> bool {
        self.0 & Self::BOLD != 0
    }
    pub fn is_underline(&self) -> bool {
        self.0 & Self::UNDERLINE != 0
    }
    pub fn is_inverse(&self) -> bool {
        self.0 & Self::INVERSE != 0
    }
}

impl Default for Attributes {
    fn default() -> Self {
        Self(0)
    }
}
