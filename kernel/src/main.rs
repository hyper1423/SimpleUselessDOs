#![cfg_attr(not(test), no_std)]
#![no_main]

mod vga;

#[unsafe(no_mangle)]
fn _start() {
    write_str(0, "Hello!".as_bytes(), 15);
    panic!("aa");
    loop {};
}

fn write_char(offset: usize, char: u8, color: u8) {
    let word = ((color as u16) << 8) | (char as u16);
    unsafe {
        core::ptr::write_volatile(
            (0xB8000 as *mut u16).wrapping_add(offset), 
            word
        );
    }
}

fn write_str(offset: usize, string: &[u8], color: u8) {
    for (i, ch) in string.iter().enumerate() {
        write_char(offset+i, *ch, color);
    }
}

use core::panic::PanicInfo;

#[panic_handler]
fn panic(info: &PanicInfo) -> ! {
    write_str(915, "YOU DIED".as_bytes(), 0b01001111);
    loop {}
}