use abi::{
    error::Errno,
    syscall::{DEVICE_CALL_ID, POWEROFF_OP, TEST_OP},
};

use crate::syscall;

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
