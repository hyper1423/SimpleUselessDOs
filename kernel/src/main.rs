#![cfg_attr(not(test), no_std)]
#![no_main]
#![warn(missing_debug_implementations)]

pub use sudo;

use core::{arch::asm, fmt::Write, mem::ManuallyDrop};
// use sudo::arch::default::{self, IntGuard};
use sudo::{io::{self, BufRead as _, Read, log}, machine};

#[unsafe(no_mangle)]
fn _start() -> ! {
    extern crate alloc;
    use alloc::boxed::Box;

    io::set_stdout(Box::new(machine::current::stdout_device()));

    log::warn!("Warning? Don't worry");
    // log::info!("{:?}", );
    let mut foo: u64 = 1;
    let mut bar: u64 = 2;
    let mut vec = alloc::vec![&raw mut foo, &raw mut bar];
    for i in 0..100000 {
        vec.push((&raw mut foo).wrapping_add(i));
        // vec[0] = ;
        // log::info!("{:?}", vec);
    }

    let mut state = machine::current::init();

    // machine::current::test(&mut state);
    machine::current::test();
    // state.idt_state.get_idt_mut().unwrap().
    // panic!();
    loop {
        // let a = IntGuard::new(());
        let mut buf = alloc::string::String::new();
        io::stdin().read_line(&mut buf).unwrap();
        log::info!("{:?}", buf);
        core::hint::spin_loop();
        // for _ in 0..10000000 {}
        // drop(a);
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