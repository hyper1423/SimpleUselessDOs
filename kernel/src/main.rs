#![cfg_attr(not(test), no_std)]
#![no_main]
#![warn(missing_debug_implementations)]

pub use sudo;

use core::{arch::asm, fmt::Write, mem::ManuallyDrop};
// use sudo::arch::default::{self, IntGuard};
use sudo::{io::{self, BufRead as _, Read, log}, machine, submodules};

#[unsafe(no_mangle)]
fn _start() -> ! {
    extern crate alloc;
    use alloc::boxed::Box;

    io::set_stdout(Box::new(machine::current::stdout_device()));

    log::warn!("Warning? Don't worry");

    let mut state = machine::current::init();

    machine::current::test();
    submodules::shell::main().unwrap();

    log::error!("Nothing running rn");
    loop {
        core::hint::spin_loop();
    }
}

use core::panic::PanicInfo;

#[panic_handler]
fn panic(info: &PanicInfo) -> ! {
    let logger = machine::current::stdout_unlocked();
    
    unsafe {
        (*logger).seek(0);
        writeln!(*logger).unwrap();
        writeln!(*logger).unwrap();
        writeln!(*logger).unwrap();
        writeln!(*logger).unwrap();
        writeln!(*logger, "Kernel panicked!").unwrap();
        writeln!(*logger).unwrap();
        writeln!(*logger, "{}", info.message()).unwrap();
        writeln!(*logger).unwrap();
        write!(*logger, "Location: ").unwrap();
        if let Some(location) = info.location() {
            writeln!(*logger, "{}", location).unwrap();
        } else {
            writeln!(*logger, "(not provided)").unwrap();
        }
    }

    unsafe {
        
    }

    loop { core::hint::spin_loop(); }
}