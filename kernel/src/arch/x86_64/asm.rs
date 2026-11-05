use core::arch::asm;

pub unsafe fn inb(src_port: u16) -> u8 {
    let dst: u8;
    unsafe {
        asm!(
            "in {}, dx",
            out(reg_byte) dst,
            in("dx") src_port,
        )
    }
    return dst;
}

pub unsafe fn outb(dst_port: u16, src: u8) {
    unsafe {
        asm!(
            "out dx, {}",
            in(reg_byte) src,
            in("dx") dst_port,
        )
    }
}

pub unsafe fn rep_stosw(dst: *mut u16, data: u16, cnt: usize) {
    unsafe {
        asm!(
            "rep stosw",
            inout("rdi") dst => _,
            inout("rcx") cnt => _,
            in("ax") data,
        );
    }
}

pub unsafe fn rep_movsw(src: *mut u16, dst: *mut u16, cnt: usize) {
    unsafe {
        asm!(
            "rep movsw",
            inout("rsi") src => _,
            inout("rdi") dst => _,
            inout("rcx") cnt => _,
        );
    }
}

pub unsafe fn rep_movsw_reversed(src: *mut u16, dst: *mut u16, cnt: usize) {
    unsafe {
        asm!(
            "std",
            "rep movsw",
            "cld",
            inout("rsi") src => _,
            inout("rdi") dst => _,
            inout("rcx") cnt => _,
        );
    }
}

pub unsafe fn dump_and_halt(r8: u64, r9: u64, r10: u64, r11: u64) -> ! {
    unsafe {
        asm!(
            "hlt",
            in("r8") r8,
            in("r9") r9,
            in("r10") r10,
            in("r11") r11,
        );
    }
    unreachable!();
}

pub unsafe fn nop() {
    unsafe { asm!("nop"); }
}