#![cfg_attr(not(test), no_std)]
#![no_main]

mod arch;
mod io;
mod utils;
mod alloc;

use core::fmt::Write;
use arch::default;

#[unsafe(no_mangle)]
fn _start() -> ! {
    let mut state = default::arch_init();
    // state.tty.write_str("Hello!").unwrap();
    lemmetestsomething(&mut state.tty);

    // loop {
    //     state.tty.backspace().unwrap();
    //     for _ in 0..1000000 {}
    // }
    // panic!("Asdf");
    loop {};
}

use core::panic::PanicInfo;

use crate::arch::x86_64::vga::{VgaTextMode, lemmetestsomething};

#[panic_handler]
fn panic(info: &PanicInfo) -> ! {
    let logger = default::TTY_UNLOCKED.get();

    unsafe {
        (*logger).seek(0);
        writeln!(*logger, "Kernel panicked!").unwrap();
        writeln!(*logger, "Message: {}", info.message()).unwrap();
        write!(*logger, "Location: ").unwrap();
        if let Some(location) = info.location() {
            writeln!(*logger, "{}", location).unwrap();
        } else {
            writeln!(*logger, "(not provided)").unwrap();
        }
        (*logger).seek(916);
        writeln!(*logger, "YOU DIED").unwrap();
    }

    loop {}
}