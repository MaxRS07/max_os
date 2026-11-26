#[repr(transparent)]
pub struct MapProt(u32);
impl MapProt {
    pub const READ: Self = Self(1);
    pub const WRITE: Self = Self(2);
    pub const EXEC: Self = Self(4);

    pub const RW: Self = Self(3);
    pub const RE: Self = Self(5);
    pub const WE: Self = Self(6);
    pub const RWX: Self = Self(7);

    pub fn from_raw(value: u32) -> Self {
        Self(value & 0b111)
    }
    pub fn to_raw(&self) -> u32 {
        self.0
    }
}

// Map flags
