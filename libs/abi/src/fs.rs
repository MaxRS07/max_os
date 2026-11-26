#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum SeekMode {
    /// Sets the cursor position to `offset`
    Set = 0,
    /// Shifts the cursor position by `offset`
    Current = 1,
    /// Sets the cursor position to file size + `offset`
    End = 2,
}

impl SeekMode {
    pub fn to_raw(self) -> usize {
        self as u8 as usize
    }
}
