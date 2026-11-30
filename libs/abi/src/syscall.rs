// Device syscall id
pub const DEVICE_CALL_ID: usize = 0;
// Operation ids
pub const POWEROFF_OP: usize = 0;
pub const TEST_OP: usize = 1;

/* File System */
// Syscall Id
pub const FS_CALL_ID: usize = 2;
// Op ids
pub const OPEN_OP: usize = 0;
pub const READ_OP: usize = 1;
pub const WRITE_OP: usize = 2;
pub const CLOSE_OP: usize = 3;
pub const SEEK_OP: usize = 4;

/* Thread */
// Sycall ID
pub const MEM_CALL_ID: usize = 1;
// Operation Ids
pub const MAP_OP: usize = 0;
pub const UNMAP_OP: usize = 1;
pub const LOCK_OP: usize = 2;
pub const UNLOCK_OP: usize = 3;

/* process */
// Sycall ID
pub const PROCESS_CALL_ID: usize = 4;
// Operation IDs
pub const PROCESS_CUR_OP: usize = 0;
pub const PROCESS_SPAWN_OP: usize = 1;
pub const PROCESS_FORK_OP: usize = 2;
pub const PROCESS_WAIT_OP: usize = 3;
pub const PROCESS_KILL_OP: usize = 4;

/* Thread */
// Sycall ID
pub const THREAD_CALL_ID: usize = 3;
// Operation IDs
pub const THREAD_SPAWN_OP: usize = 0;
pub const THREAD_YIELD_OP: usize = 1;
pub const THREAD_CANCEL_OP: usize = 2;
pub const THREAD_EXIT_OP: usize = 3;
