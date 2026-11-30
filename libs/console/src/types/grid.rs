use alloc::vec::Vec;

use crate::types::cell::Cell;

pub struct Grid {
    /// Width in cells
    width: usize,
    /// Height in cells
    height: usize,
    /// width * height cells
    cells: Vec<Cell>,
}
