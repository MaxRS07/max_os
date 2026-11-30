use abi::{
    alloc::boxed::Box,
    error::Errno,
    syscall::{THREAD_CALL_ID, THREAD_CANCEL_OP, THREAD_EXIT_OP, THREAD_SPAWN_OP, THREAD_YIELD_OP},
};

use crate::syscall;

/// Spawns a thread on the calling process named `name` with entry `f`
pub fn tspawn<E: FnOnce() + Send + 'static>(name: &str, f: E) -> Result<usize, Errno> {
    let name_ptr = name.as_ptr() as usize;
    let name_len = name.len();
    let arg = Box::into_raw(Box::new(f)) as usize;
    let entry = trampoline::<E> as *const () as usize;

    match unsafe {
        syscall!(
            THREAD_CALL_ID,
            THREAD_SPAWN_OP,
            name_ptr,
            name_len,
            entry,
            arg
        )
    } {
        Ok(tid) => Ok(tid),
        Err(e) => {
            drop(unsafe { Box::from_raw(arg as *mut usize) });
            Err(e)
        }
    }
}
/// Exits the calling thread with code: `code`
pub fn texit(code: usize) -> ! {
    unsafe {
        let _ = syscall!(THREAD_CALL_ID, THREAD_EXIT_OP, code);
    }
    loop {}
}

/// cancels the thread with id: `thread_id` on the calling process. Use exit to cancel the calling thread.
pub fn tcancel(thread_id: usize) -> Result<(), Errno> {
    unsafe {
        syscall!(THREAD_CALL_ID, THREAD_CANCEL_OP, thread_id)?;
    }
    Ok(())
}
/// forces the calling thread to yield
pub fn tyield() -> Result<(), Errno> {
    unsafe { syscall!(THREAD_CALL_ID, THREAD_YIELD_OP)? };
    Ok(())
}

extern "C" fn trampoline<F: FnOnce()>(arg: usize) -> ! {
    let f = unsafe { Box::from_raw(arg as *mut F) };
    f();
    texit(0)
}
