use crate::arch::x86_64::asm::*;
use crate::arch::x86_64::vga::VgaEntry;

pub const VGA_BUFFER: *mut VgaEntry = 0xffff_ffff_800b_8000 as *mut VgaEntry;

pub const VGA_WIDTH: usize = 80;
pub const VGA_HEIGHT: usize = 25;

/// measured in words (2 bytes) !!!
pub const VGA_BUFFER_SIZE: usize = VGA_WIDTH * VGA_HEIGHT;


pub const VGA_PORT_ADDR: u16 = 0x3d4;
pub const VGA_PORT_DATA: u16 = 0x3d5;

pub const VGA_REG_CURSOR_START: u8 = 0x0a;
pub const VGA_REG_CURSOR_LOCATION_HIGH: u8 = 0x0e; // help why is this big endian
pub const VGA_REG_CURSOR_LOCATION_LOW: u8 = 0x0f;

pub unsafe fn vga_readwrite<F: Fn(u8) -> u8>(reg: u8, f: F) {
    unsafe {
        outb(VGA_PORT_ADDR, reg);
        outb(VGA_PORT_DATA, f(inb(VGA_PORT_DATA)));
    }
}

pub unsafe fn vga_write(reg: u8, value: u8) {
    unsafe {
        outb(VGA_PORT_ADDR, reg);
        outb(VGA_PORT_DATA, value);
    }
}