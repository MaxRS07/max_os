use abi::{
    error::Errno,
    syscall::{
        PROCESS_CALL_ID, PROCESS_CUR_OP, PROCESS_FORK_OP, PROCESS_KILL_OP, PROCESS_SPAWN_OP,
    },
};

use crate::syscall;

/// returns the PID of the current running process
pub fn ppid() -> Result<usize, Errno> {
    unsafe { syscall!(PROCESS_CALL_ID, PROCESS_CUR_OP) }
}
/// Creates a new blank process. Returns the PID of the new thread
pub fn pspawn(name: &str) -> Result<usize, Errno> {
    let name_ptr = name.as_ptr();
    let name_len = name.len();
    unsafe {
        syscall!(
            PROCESS_CALL_ID,
            PROCESS_SPAWN_OP,
            name_ptr as usize,
            name_len
        )
    }
}
/// forks the current running thread, copying memory over. Returns the PID of the fork thread.
pub fn pfork_name(name: &str) -> Result<usize, Errno> {
    let name_ptr = name.as_ptr();
    let name_len = name.len();
    unsafe {
        syscall!(
            PROCESS_CALL_ID,
            PROCESS_FORK_OP,
            name_ptr as usize,
            name_len
        )
    }
}
pub fn pfork() -> Result<usize, Errno> {
    unsafe { syscall!(PROCESS_CALL_ID, PROCESS_FORK_OP, 0, 0) }
}
/// kills the process with the given PID
pub fn pkill(pid: usize) -> Result<(), Errno> {
    unsafe {
        syscall!(PROCESS_CALL_ID, PROCESS_KILL_OP, pid)?;
    }
    Ok(())
}
