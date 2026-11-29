#![no_std]

pub extern crate alloc;

pub mod call;
pub mod error;
pub mod fs;
pub mod helper;
pub mod mem;
pub mod op;
pub mod syscall;

/// Shift the call id this value for syscall alignment
pub const CALL_SHIFT: usize = 56;
/// Upper 8 bits are for the call id
pub const CALL_MASK: usize = 0xFF << CALL_SHIFT;
/// Lower 56 bits are for the operation
pub const OP_MASK: usize = !CALL_MASK;
