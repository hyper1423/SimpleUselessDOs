#![no_std]
#![no_main]

fn start() {
    write_str(0, "Hello!".as_bytes(), 0);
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