use core::{arch::asm, mem::MaybeUninit};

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

pub fn dump_and_halt(r8: u64, r9: u64, r10: u64, r11: u64) -> ! {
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

pub fn nop() {
    unsafe { asm!("nop"); }
}

#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct GdtInfo {
    pub limit: u16,
    pub address: u64,
}

pub unsafe fn lgdt(info: GdtInfo) {
    unsafe {
        asm!(
            "lgdt [{}]",
            in(reg) &raw const info
        )
    }
}

pub fn sgdt() -> GdtInfo {
    let mut info: MaybeUninit<GdtInfo> = MaybeUninit::uninit();
    unsafe {
        asm!(
            "sgdt [{}]",
            in(reg) info.as_mut_ptr()
        );
        info.assume_init()
    }
}

pub fn read_cs() -> u16 { let mut res; unsafe { asm!("mov {:x}, cs", out(reg) res); } res }
pub fn read_ds() -> u16 { let mut res; unsafe { asm!("mov {:x}, ds", out(reg) res); } res }
pub fn read_es() -> u16 { let mut res; unsafe { asm!("mov {:x}, es", out(reg) res); } res }
pub fn read_fs() -> u16 { let mut res; unsafe { asm!("mov {:x}, fs", out(reg) res); } res }
pub fn read_gs() -> u16 { let mut res; unsafe { asm!("mov {:x}, gs", out(reg) res); } res }
pub fn read_ss() -> u16 { let mut res; unsafe { asm!("mov {:x}, ss", out(reg) res); } res }

/// HYPER UNSAFE: may result in a triple fault
pub unsafe fn write_cs(value: u16) {
    #[repr(C, packed)]
    struct FarJmpPayload { addr: u64, seg: u16 }

    let mut tmp = FarJmpPayload { addr: 0, seg: value };
    unsafe {
        let dest: u64;
        asm!(
            "movq $67f, {}",
            out(reg) dest,
            options(att_syntax) // intel syntax keeps doing [67f], not 67f, smh??
        );
        tmp.addr = dest;
        asm!(
            "ljmp [{}]",
            "67:",
            in(reg) &raw const tmp
        );
    }
}
pub unsafe fn write_ds(value: u16) { unsafe { asm!("mov ds, {:x}", in(reg) value); } }
pub unsafe fn write_es(value: u16) { unsafe { asm!("mov es, {:x}", in(reg) value); } }
pub unsafe fn write_fs(value: u16) { unsafe { asm!("mov fs, {:x}", in(reg) value); } }
pub unsafe fn write_gs(value: u16) { unsafe { asm!("mov gs, {:x}", in(reg) value); } }
pub unsafe fn write_ss(value: u16) { unsafe { asm!("mov ss, {:x}", in(reg) value); } }

#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct IdtInfo {
    pub limit: u16,
    pub address: u64,
}

pub unsafe fn lidt(info: IdtInfo) {
    unsafe {
        asm!(
            "lidt [{}]",
            in(reg) &raw const info
        )
    }
}

pub fn sidt() -> IdtInfo {
    let mut info: MaybeUninit<IdtInfo> = MaybeUninit::uninit();
    unsafe {
        asm!(
            "sidt [{}]",
            in(reg) info.as_mut_ptr()
        );
        info.assume_init()
    }
}

#[inline(always)]
pub unsafe fn sti() { unsafe { asm!("sti"); } }
pub fn cli() { unsafe { asm!("cli"); } }

#[derive(Debug)]
pub struct Rflags(u64);

pub fn read_rflags() -> Rflags {
    unsafe {
        let res: u64;
        asm!(
            "pushfq",
            "pop {}",
            out(reg) res,
        );
        Rflags(res)
    }
}

#[derive(Debug)]
pub enum FlagBit {
    Cf = 0,
    Pf = 2,
    Af = 4,
    If = 9,
}

pub fn bit_of_flag(flags: Rflags, bit: FlagBit) -> bool {
    (flags.0 & (1 << bit as usize)) != 0
}