/// Represents a single character to be displayed in the console
pub struct Cell {
    char: char,
    color: Color,
}

pub struct Color {
    r: u8,
    g: u8,
    b: u8,
}

pub struct Attrs {}
