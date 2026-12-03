use crate::drivers::vga::vga_entry::VgaEntry;

pub const VGA_BUFFER: *mut VgaEntry = 0xffff_ffff_800b_8000 as *mut VgaEntry;

pub const VGA_WIDTH: usize = 80;
pub const VGA_HEIGHT: usize = 25;

/// measured in words (2 bytes) !!!
pub const VGA_BUFFER_SIZE: usize = VGA_WIDTH * VGA_HEIGHT;

pub const VGA_REG_CURSOR_START: u8 = 0x0a;
pub const VGA_REG_CURSOR_LOCATION_HIGH: u8 = 0x0e; // help why is this big endian
pub const VGA_REG_CURSOR_LOCATION_LOW: u8 = 0x0f;

use crate::machine::current::io;
use crate::utils::sync::take_once;
use core::marker::PhantomData;

#[derive(Debug)]
pub struct VgaTextMode {
    _buffer: PhantomData<[VgaEntry; VGA_BUFFER_SIZE]>
}

take_once!(VgaTextMode, VgaTextMode { _buffer: PhantomData });

impl VgaTextMode {
    /// Intended for internal use
    pub(super) const unsafe fn new_unchecked() -> Self { Self { _buffer: PhantomData } }

    /// UB if offset is out of bounds
    pub unsafe fn write_unchecked(&mut self, offset: usize, entry: VgaEntry) {
        // SAFETY: upheld by caller
        unsafe { io::vga::write_unchecked(offset, entry); }
    }

    /// UB if offset is out of bounds
    pub unsafe fn read_unchecked(&mut self, offset: usize) -> VgaEntry {
        // SAFETY: upheld by caller
        unsafe { io::vga::read_unchecked(offset) }
    }

    pub fn clear(&mut self, fill_color: u8) {
        io::vga::clear(fill_color);
    }

    /// UB if offset goes out of bounds
    pub unsafe fn shift(&mut self, offset: isize, fill_color: u8) {
        if offset == 0 { return; }

        let offset_abs = offset.unsigned_abs();

        // SAFETY: Assuming offset is in bounds, it modifies the VGA buffer only, which is semantically owned by self
        if offset > 0 {
            unsafe { io::vga::shift_fw(offset_abs, fill_color); }
        } else {
            unsafe { io::vga::shift_bw(offset_abs, fill_color); }
        }
    }

    pub fn enable_cursor(&mut self) {
        // Register address: 0x0A (Cursor Start Register)
        // Register data: clear bit 5 (Disable Cursor)
        io::vga::vga_readwrite(VGA_REG_CURSOR_START, |v| v & 0b11011111);
    }
    
    pub fn disable_cursor(&mut self) {
        // Register address: 0x0A (Cursor Start Register)
        // Register data: set bit 5 (Disable Cursor)
        io::vga::vga_readwrite(VGA_REG_CURSOR_START, |v| v | 0b00100000);
    }
    
    pub fn move_cursor(&mut self, pos: u16) {
        // Register address: 0x0F (Cursor Location Low Register)
        // Register data: the low byte of pos
        io::vga::vga_write(VGA_REG_CURSOR_LOCATION_LOW, pos as u8);
        
        // Register address: 0x0E (Cursor Location High Register)
        // Register data: the high byte of pos
        io::vga::vga_write(VGA_REG_CURSOR_LOCATION_HIGH, (pos >> 8) as u8);
    }
}