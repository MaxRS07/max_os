use crate::text::{font::Font, fonts::modernos::PC_FACE_MODERNDOS};

pub mod modernos;

#[derive(Clone, Copy)]
pub enum SystemFont {
    MODERNOS8X16,
}

impl SystemFont {
    pub fn get(self) -> &'static dyn Font {
        match self {
            Self::MODERNOS8X16 => &PC_FACE_MODERNDOS,
        }
    }
}
