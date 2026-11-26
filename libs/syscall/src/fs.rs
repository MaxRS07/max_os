use abi::{error::Errno, types::fs::SeekMode};

use crate::syscall;

pub const FS_CALL_ID: usize = 2;
pub const OPEN_OP: usize = 0;
pub const READ_OP: usize = 1;
pub const WRITE_OP: usize = 2;
pub const CLOSE_OP: usize = 3;
pub const SEEK_OP: usize = 4;

/// Opens a file on this process for access under `mode`. Returns a file handle id.
pub fn fsopen(path: &str, mode: SeekMode) -> Result<usize, Errno> {
    unsafe { syscall!(FS_CALL_ID, OPEN_OP, mode.to_raw()) }
}
/// Reads contents of file with descriptor `id` into `buffer` as bytes. Reads from cursor postion with buffer length.
pub fn fsread(fd: usize, buffer: &mut [u8]) -> Result<usize, Errno> {
    let buffer_ptr = buffer.as_mut_ptr() as usize;
    let buffer_len = buffer.len();
    unsafe { syscall!(FS_CALL_ID, READ_OP, buffer_ptr, buffer_len) }
}
/// Writes bytes from `buffer` into the file descriptor. Writes to cursor postion with buffer length.
pub fn fswrite(fd: usize, buffer: &[u8]) -> Result<usize, Errno> {
    let buffer_ptr = buffer.as_ptr() as usize;
    let buffer_len = buffer.len();
    unsafe { syscall!(FS_CALL_ID, WRITE_OP, buffer_ptr, buffer_len) }
}
/// Moves the cursor by `offset` bytes from position specified by mode. Returns the absolute cursor postion.
pub fn fsseek(fd: usize, offset: usize, mode: usize) -> Result<usize, Errno> {
    unsafe { syscall!(FS_CALL_ID, SEEK_OP, offset, mode) }
}
/// Closes a file descriptor, freeing the fd slot
pub fn fsclose(fd: usize) -> Result<usize, Errno> {
    unsafe { syscall!(FS_CALL_ID, CLOSE_OP, fd) }
}
