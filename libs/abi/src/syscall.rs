pub const DEVICE_CALL_ID: usize = 0;

pub const POWEROFF_OP: usize = 0;
pub const TEST_OP: usize = 1;

pub const FS_CALL_ID: usize = 2;
pub const OPEN_OP: usize = 0;
pub const READ_OP: usize = 1;
pub const WRITE_OP: usize = 2;
pub const CLOSE_OP: usize = 3;
pub const SEEK_OP: usize = 4;

pub const MEM_CALL_ID: usize = 0;

pub const MAP_OP: usize = 0;
pub const UNMAP_OP: usize = 1;
pub const LOCK_OP: usize = 2;
pub const UNLOCK_OP: usize = 3;

pub const PROCESS_ID: usize = 4;

pub const CURRENT_PID_OP: usize = 0;
pub const SPAWN_OP: usize = 1;
pub const FORK_OP: usize = 2;
pub const WAIT_OP: usize = 3;
pub const KILL_OP: usize = 4;

pub const THREAD_ID: usize = 0;

pub const SPAWN_OP: usize = 0;
pub const YIELD_OP: usize = 1;
pub const CANCEL_OP: usize = 2;
pub const EXIT_OP: usize = 3;
