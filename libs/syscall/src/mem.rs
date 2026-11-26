use abi::{call::Syscall, error::Errno, types::mem::MapProt};

use crate::syscall;

pub const MEM_CALL_ID: usize = 0;

pub const MAP_OP: usize = 0;
pub const UNMAP_OP: usize = 1;
pub const LOCK_OP: usize = 2;
pub const UNLOCK_OP: usize = 3;

/// Maps `size` bytes in RAM to the calling process. Retuns [`Ok`] containing the virtual address of the start of the mapped block.
pub fn malloc(size: usize) -> Result<usize, Errno> {
    let perms = abi::types::mem::MapProt::RW;
    mmap_raw(0, size, perms.to_raw())
}
/// Maps `size` bytes in RAM to the calling process at the virtual address `virt_addr`.
/// Regions are mapped with `perms`. Retuns [`Ok`] containing the virtual address of the start of the mapped block.
///
/// If virt_addr is non-zero, the memory will be forced to the specified address. If the address is already mapped, this will [`Err`]. Otherwise, the kernel will choose unmapped memory.
pub fn mmap_raw(virt_addr: usize, size: usize, perms: u32) -> Result<usize, Errno> {
    let perms = MapProt::from_raw(perms);
    unsafe {
        syscall!(
            MEM_CALL_ID,
            MAP_OP,
            virt_addr,
            size,
            perms.to_raw() as usize
        )
    }
}

pub fn mlock() {}
pub fn munlock() {}
