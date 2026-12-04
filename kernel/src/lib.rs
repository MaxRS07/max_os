#![no_std]

extern crate alloc;

pub mod arch;
pub mod boot;
pub mod console;
pub mod drivers;
pub mod fs;
pub mod mm;
pub mod sched;
pub mod syscall;

use core::{arch::global_asm, fmt::Write, panic, time::Duration};

use ::console::types::{
    console::Console,
    renderer::{CELL_HEIGHT, CELL_WIDTH, ConsoleRenderer},
    terminal::Terminal,
};
use graphics::{
    device::GpuDevice,
    text::fonts::{SystemFont::MODERNOS8X16, modernos::PC_FACE_MODERNDOS},
};
use log::{debug, error, info, warn};
use sdt::fdt::GLOBAL_FDT;
use sync::{mutex::Mutex, oncelock::OnceLock};
use time::global_time::GlobalTimer;

use crate::{
    arch::riscv::{self, interrupt::handler::schedule_interrupt_timer},
    drivers::{block::BLOCK_DEVICE, gpu::GPU_DEVICE, time::GLOBAL_TIME},
    mm::{_boot_stack_bottom, _boot_stack_top},
    sched::{SCHEDULER, ZOMBIE_PROCESSES, process::Process, spawn_thread, yield_thread},
};

global_asm!(include_str!("boot.s"));

pub static CONSOLE: OnceLock<Mutex<Console>> = OnceLock::new();

#[unsafe(no_mangle)]
pub extern "C" fn kernel_main(hart_id: usize, fdt_ptr: *const u8) -> ! {
    println!("Entered kernel in S mode. Hardware thread {}.", hart_id);
    mm::init(fdt_ptr); // global allocator & fdt

    let Some(fdt) = GLOBAL_FDT.get() else {
        panic!("Failed to parse device tree");
    };
    riscv::setup();

    info!("Entry on hart id: {}", hart_id);
    info!("Detected RAM: {} bytes", fdt.memory.size);

    mmio::probe_mmio_devices(fdt, |id, mmio_idx| match id {
        // 1 => drivers::net::ini,
        2 => drivers::block::init(fdt, mmio_idx),
        16 => drivers::gpu::init(fdt, mmio_idx),
        18 => drivers::input::init(fdt, mmio_idx),
        _ => {}
    });

    if let Some(blk_dev) = unsafe { BLOCK_DEVICE.get_mut() } {
        debug!("Initializing file system");
        match fs::fs_init(&mut **blk_dev, fdt.get_arg("remount")) {
            Ok(_) => debug!("Initialized file system"),
            Err(msg) => warn!("Failed to initialize file system: {msg:?}"),
        }
    }

    if let Some(gpu) = GPU_DEVICE.get() {
        let mut g = gpu.lock();
        let dims = g.dimensions();
        let mut console = Console::new(dims.0 as usize / CELL_WIDTH, dims.1 as usize / CELL_HEIGHT);
        let _ = console.terminal.write_str(&"Max".repeat(100));
        console.draw(g.framebuffer());
        let _ = g.flush();
        debug!("Showing console");
        CONSOLE.set(Mutex::new(console));
    } else {
        warn!("Failed to get gpu device")
    }

    schedule_interrupt_timer(10_000_000);

    info!("Kernel initialized successfully, entering main loop");
    unsafe {
        let stack_top = _boot_stack_top as *const u8;
        let stack_bottom = _boot_stack_bottom as *const u8;
        info!("Loaded stack");
        if let Err(msg) = sched::init_scheduler(stack_top, stack_bottom) {
            error!("{msg}");
        }
        info!("Scheduler initialized");
    }
    match Process::spawn("user_test") {
        Ok(pid) => info!("Spawned user process with pid: {pid}"),
        Err(err) => error!("Failed to spawn user process: {err}"),
    }
    loop {
        unsafe {
            ZOMBIE_PROCESSES.lock().clear();
            core::arch::asm!("wfi", options(nomem, nostack, preserves_flags));
        }
    }
}
