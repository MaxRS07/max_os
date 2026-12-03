use graphics::drawing::bgra::Bgra;

pub static BLACK: Bgra = Bgra::new(0, 0, 0, 0);
pub static RED: Bgra = Bgra::new(0, 0, 170, 0);
pub static GREEN: Bgra = Bgra::new(0, 170, 0, 0);
pub static YELLOW: Bgra = Bgra::new(0, 85, 170, 0);
pub static BLUE: Bgra = Bgra::new(170, 0, 0, 0);
pub static MAGENTA: Bgra = Bgra::new(170, 0, 170, 0);
pub static CYAN: Bgra = Bgra::new(170, 170, 0, 0);
pub static WHITE: Bgra = Bgra::new(170, 170, 170, 0);
pub static BRIGHT_BLACK: Bgra = Bgra::new(85, 85, 85, 0);
pub static BRIGHT_RED: Bgra = Bgra::new(85, 85, 255, 0);
pub static BRIGHT_GREEN: Bgra = Bgra::new(85, 255, 85, 0);
pub static BRIGHT_YELLOW: Bgra = Bgra::new(85, 255, 255, 0);
pub static BRIGHT_BLUE: Bgra = Bgra::new(255, 85, 85, 0);
pub static BRIGHT_MAGENTA: Bgra = Bgra::new(255, 85, 255, 0);
pub static BRIGHT_CYAN: Bgra = Bgra::new(255, 255, 85, 0);
pub static BRIGHT_WHITE: Bgra = Bgra::new(255, 255, 255, 0);
pub static TRANSPARENT: Bgra = Bgra::new(0, 0, 0, 0);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Ansi16 {
    #[default]
    Black,
    Red,
    Green,
    Yellow,
    Blue,
    Magenta,
    Cyan,
    White,
    BrightBlack,
    BrightRed,
    BrightGreen,
    BrightYellow,
    BrightBlue,
    BrightMagenta,
    BrightCyan,
    BrightWhite,
    Transparent,
}

impl Ansi16 {
    pub fn bgra(&self) -> Bgra {
        match self {
            Self::Black => BLACK,
            Self::Red => RED,
            Self::Green => GREEN,
            Self::Yellow => YELLOW,
            Self::Blue => BLUE,
            Self::Magenta => MAGENTA,
            Self::Cyan => CYAN,
            Self::White => WHITE,
            Self::BrightBlack => BRIGHT_BLACK,
            Self::BrightRed => BRIGHT_RED,
            Self::BrightGreen => BRIGHT_GREEN,
            Self::BrightYellow => BRIGHT_YELLOW,
            Self::BrightBlue => BRIGHT_BLUE,
            Self::BrightMagenta => BRIGHT_MAGENTA,
            Self::BrightCyan => BRIGHT_CYAN,
            Self::BrightWhite => BRIGHT_WHITE,
            Self::Transparent => TRANSPARENT,
        }
    }
}
