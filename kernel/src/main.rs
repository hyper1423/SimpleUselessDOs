#![cfg_attr(not(test), no_std)]
#![no_main]
#![warn(missing_debug_implementations)]

pub use sudo;

use core::fmt::Write;
use sudo::arch::default::{self, IntGuard};
use sudo::io::{stdio, log};

#[unsafe(no_mangle)]
fn _start() -> ! {
    stdio::set_stdout(default::stdout_device());
    log::warn!("Warning? Don't worry");

    let mut state = default::arch_init();

    default::test(&mut state);
    // state.idt_state.get_idt_mut().unwrap().
    // panic!();
    loop {
        // let a = IntGuard::new(());
        core::hint::spin_loop();
        // for _ in 0..10000000 {}
        // drop(a);
    }
}

use core::panic::PanicInfo;

#[panic_handler]
fn panic(info: &PanicInfo) -> ! {
    let logger = default::TTY_UNLOCKED.get();
    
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