pub mod pic {
    use crate::arch::current::asm::*;

    const MASTER_CMD: u16 = 0x0020;
    const MASTER_DATA: u16 = 0x0021;
    const SLAVE_CMD: u16 = 0x00A0;
    const SLAVE_DATA: u16 = 0x00A1;

    pub fn read_cmd_master() -> u8 {
        unsafe { inb(MASTER_CMD) }
    }
    pub unsafe fn write_cmd_master(x: u8) {
        unsafe { outb(MASTER_CMD, x); }
    }
    pub fn read_data_master() -> u8 {
        unsafe { inb(MASTER_DATA) }
    }
    pub unsafe fn write_data_master(x: u8) {
        unsafe { outb(MASTER_DATA, x); }
    }
    pub fn read_cmd_slave() -> u8 {
        unsafe { inb(SLAVE_CMD) }
    }
    pub unsafe fn write_cmd_slave(x: u8) {
        unsafe { outb(SLAVE_CMD, x); }
    }
    pub fn read_data_slave() -> u8 {
        unsafe { inb(SLAVE_DATA) }
    }
    pub unsafe fn write_data_slave(x: u8) {
        unsafe { outb(SLAVE_DATA, x); }
    }
}

pub mod ps2 {
    use crate::arch::current::asm::*;

    pub const PS2_DATA_REGISTER: u16 = 0x60;
    pub const PS2_CMD_REGISTER: u16 = 0x64;

    pub fn read_data() -> u8 {
        unsafe { inb(PS2_DATA_REGISTER) }
    }
    pub fn write_data(x: u8) {
        unsafe { outb(PS2_DATA_REGISTER, x); }
    }
    pub fn read_cmd() -> u8 {
        unsafe { inb(PS2_CMD_REGISTER) }
    }
    pub fn write_cmd(x: u8) {
        unsafe { outb(PS2_CMD_REGISTER, x); }
    }
}

pub mod vga {
    use crate::{arch::current::asm::{inb, outb, rep_movsw, rep_movsw_reversed, rep_stosw}, drivers::vga::{VGA_BUFFER_SIZE, VgaEntry}};

    pub const VGA_BUFFER: *mut VgaEntry = 0xffff_ffff_800b_8000 as *mut VgaEntry;

    pub const VGA_PORT_ADDR: u16 = 0x3d4;
    pub const VGA_PORT_DATA: u16 = 0x3d5;

    pub fn vga_write(reg: u8, value: u8) {
        unsafe {
            outb(VGA_PORT_ADDR, reg);
            outb(VGA_PORT_DATA, value);
        }
    }
    pub fn vga_readwrite<F: Fn(u8) -> u8>(reg: u8, f: F) {
        unsafe {
            outb(VGA_PORT_ADDR, reg);
            outb(VGA_PORT_DATA, f(inb(VGA_PORT_DATA)));
        }
    }

    /// UB if offset is out of bounds
    pub unsafe fn write_unchecked(offset: usize, entry: VgaEntry) {
        if offset >= 10 { for _ in 0..100000 {} }
        // SAFETY: upheld by caller
        unsafe { core::ptr::write_volatile(VGA_BUFFER.wrapping_add(offset), entry) };
    }

    /// UB if offset is out of bounds
    pub unsafe fn read_unchecked(offset: usize) -> VgaEntry {
        // SAFETY: upheld by caller
        unsafe { core::ptr::read_volatile(VGA_BUFFER.wrapping_add(offset)) }
    }

    pub fn clear(fill_color: u8) {
        // SAFETY: fills the VGA buffer only
        unsafe {
            // memset(buffer, fill_color << 8, sz);
            rep_stosw(
                VGA_BUFFER as *mut u16,
                (fill_color as u16) << 8,
                VGA_BUFFER_SIZE,
            );
        }
    }

    pub unsafe fn shift_fw(offset: usize, fill_color: u8) {
        // SAFETY: upheld by caller
        unsafe {
            // memmove(buffer+sz-1, buffer+sz-1 - offset, sz - offset);
            // reversed because it would clobber src otherwise
            rep_movsw_reversed(
                VGA_BUFFER.wrapping_add(VGA_BUFFER_SIZE-1 - offset) as *mut u16,
                VGA_BUFFER.wrapping_add(VGA_BUFFER_SIZE-1) as *mut u16,
                VGA_BUFFER_SIZE - offset,
            );
        
            // memset(buffer, fill_color << 8, offset);
            // fill blank
            rep_stosw(
                VGA_BUFFER as *mut u16,
                (fill_color as u16) << 8,
                offset,
            );
        }
    }
    pub unsafe fn shift_bw(offset: usize, fill_color: u8) {
        // SAFETY: upheld by caller
        unsafe {
            // memmove(buffer + offset, buffer, sz - offset);
            rep_movsw(
                VGA_BUFFER.wrapping_add(offset) as *mut u16,
                VGA_BUFFER as *mut u16,
                VGA_BUFFER_SIZE - offset,
            );

            // memset(buffer+sz - offset, fill_color << 8, offset);
            // fill blank
            rep_stosw(
                VGA_BUFFER.wrapping_add(VGA_BUFFER_SIZE - offset) as *mut u16,
                (fill_color as u16) << 8,
                offset,
            );
        }
    }
}

