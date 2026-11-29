use abi::{error::Errno, fs::SeekMode, syscall::*};

use crate::syscall;

/// Opens a file on this process for access under `mode`. Returns a file handle id.
pub fn fsopen(path: &str, mode: SeekMode) -> Result<usize, Errno> {
    let path_ptr = path.as_ptr() as usize;
    let path_len = path.len();
    unsafe { syscall!(FS_CALL_ID, OPEN_OP, path_ptr, path_len, mode.to_raw()) }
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
    unsafe { syscall!(FS_CALL_ID, WRITE_OP, fd, buffer_ptr, buffer_len) }
}
/// Moves the cursor by `offset` bytes from position specified by mode. Returns the absolute cursor postion.
pub fn fsseek(fd: usize, offset: usize, mode: usize) -> Result<usize, Errno> {
    unsafe { syscall!(FS_CALL_ID, SEEK_OP, fd, offset, mode) }
}
/// Closes a file descriptor, freeing the fd slot
pub fn fsclose(fd: usize) -> Result<usize, Errno> {
    unsafe { syscall!(FS_CALL_ID, CLOSE_OP, fd) }
}
