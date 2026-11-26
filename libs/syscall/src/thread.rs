use abi::{alloc::boxed::Box, error::Errno};

use crate::syscall;

pub const THREAD_ID: usize = 0;

pub const SPAWN_OP: usize = 0;
pub const YIELD_OP: usize = 1;
pub const CANCEL_OP: usize = 2;
pub const EXIT_OP: usize = 3;

/// Spawns a thread on the calling process named `name` with entry `f`
pub fn tspawn<E: FnOnce() + Send + 'static>(name: &str, f: E) -> Result<usize, Errno> {
    let name_ptr = name.as_ptr() as usize;
    let name_len = name.len();
    let arg = Box::into_raw(Box::new(f)) as usize;
    let entry = trampoline::<E> as usize;

    unsafe { syscall!(THREAD_ID, SPAWN_OP, name_ptr, name_len, entry) }
}
/// Exits the calling thread with code: `code`
pub fn texit(code: usize) -> ! {
    unsafe {
        syscall!(THREAD_ID, EXIT_OP, code);
    }
    loop {}
}

/// cancels the thread with id: `thread_id` on the calling process. Use exit to cancel the calling thread.
pub fn tcancel(thread_id: usize) -> Result<(), Errno> {
    unsafe {
        syscall!(THREAD_ID, CANCEL_OP, thread_id)?;
    }
    Ok(())
}
/// forces the calling thread to yield
pub fn tyield() -> ! {
    unsafe { syscall!(THREAD_ID, YIELD_OP) };
    loop {}
}

extern "C" fn trampoline<F: FnOnce()>(arg: usize) -> ! {
    let f = unsafe { Box::from_raw(arg as *mut F) };
    f();
    exit(0)
}
