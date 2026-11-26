use abi::error::Errno;

use crate::syscall;

pub const DEVICE_CALL_ID: usize = 0;

pub const POWEROFF_OP: usize = 0;
pub const TEST_OP: usize = 1;

pub fn poweroff() -> Result<(), Errno> {
    let _ = unsafe {
        syscall!(DEVICE_CALL_ID, POWEROFF_OP);
    };
    loop {}
}

pub fn test() -> Result<(), Errno> {
    unsafe {
        syscall!(DEVICE_CALL_ID, TEST_OP)?;
    }
    Ok(())
}
