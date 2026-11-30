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

use core::{arch::global_asm, panic, time::Duration};

use log::{debug, error, info, warn};
use sdt::fdt::GLOBAL_FDT;
use time::global_time::GlobalTimer;

use crate::{
    arch::riscv::{self, interrupt::handler::schedule_interrupt_timer},
    drivers::{block::BLOCK_DEVICE, time::GLOBAL_TIME},
    mm::{_boot_stack_bottom, _boot_stack_top},
    sched::{SCHEDULER, ZOMBIE_PROCESSES, process::Process, spawn_thread, yield_thread},
};

global_asm!(include_str!("boot.s"));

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
    let _ = spawn_thread(0, "thread_a", thread_a_entry as *const fn() as usize, 0);
    let _ = spawn_thread(0, "thread_b", thread_b_entry as *const fn() as usize, 0);
    loop {
        unsafe {
            ZOMBIE_PROCESSES.lock().clear();
            core::arch::asm!("wfi", options(nomem, nostack, preserves_flags));
        }
    }
}

pub fn thread_a_entry() {
    let start = GLOBAL_TIME.wait().now_ms();
    info!("Thread A entered");
    while !GLOBAL_TIME.wait().elapsed_ms(start, 500) {
        let now = GLOBAL_TIME.wait().now_ms();
        let time = now - start;
        info!("yielding, {time} ms elapsed");
        yield_thread();
    }
}
pub fn thread_b_entry() {
    info!("Thread B entered")
}
