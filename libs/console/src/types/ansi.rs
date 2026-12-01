use graphics::drawing::bgr::Bgr;

pub static BLACK: Bgr = Bgr::new(0, 0, 0);
pub static RED: Bgr = Bgr::new(0, 0, 170);
pub static GREEN: Bgr = Bgr::new(0, 170, 0);
pub static YELLOW: Bgr = Bgr::new(0, 85, 170);
pub static BLUE: Bgr = Bgr::new(170, 0, 0);
pub static MAGENTA: Bgr = Bgr::new(170, 0, 170);
pub static CYAN: Bgr = Bgr::new(170, 170, 0);
pub static WHITE: Bgr = Bgr::new(170, 170, 170);
pub static BRIGHT_BLACK: Bgr = Bgr::new(85, 85, 85);
pub static BRIGHT_RED: Bgr = Bgr::new(85, 85, 255);
pub static BRIGHT_GREEN: Bgr = Bgr::new(85, 255, 85);
pub static BRIGHT_YELLOW: Bgr = Bgr::new(85, 255, 255);
pub static BRIGHT_BLUE: Bgr = Bgr::new(255, 85, 85);
pub static BRIGHT_MAGENTA: Bgr = Bgr::new(255, 85, 255);
pub static BRIGHT_CYAN: Bgr = Bgr::new(255, 255, 85);
pub static BRIGHT_WHITE: Bgr = Bgr::new(255, 255, 255);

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
}

impl Ansi16 {
    pub fn bgr(&self) -> Bgr {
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
        }
    }
}
