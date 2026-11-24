#[repr(C, packed)]
pub struct VgaEntry {
    character: u8,
    color: u8,
}

impl VgaEntry {
    pub const fn new(character: u8, color: u8) -> Self {
        VgaEntry { character, color }
    }
}

use crate::arch::x86_64::asm::*;
use crate::arch::x86_64::vga_const::*;
use crate::utils::sync::SpinOnce;
use crate::utils::sync::take_once;
use core::marker::PhantomData;
use core::sync::atomic::{AtomicBool, Ordering};

#[derive(Debug)]
pub struct VgaTextMode {
    _buffer: PhantomData<[VgaEntry; VGA_BUFFER_SIZE]>
}

take_once!(VgaTextMode { _buffer: PhantomData });

impl VgaTextMode {
    /// UB if offset is out of bounds
    unsafe fn write_unchecked(&mut self, offset: usize, entry: VgaEntry) {
        // SAFETY: offset is guaranteed to be in bounds
        unsafe { core::ptr::write_volatile(VGA_BUFFER.wrapping_add(offset), entry) };
    }

    /// UB if offset is out of bounds
    unsafe fn read_unchecked(&mut self, offset: usize) -> VgaEntry {
        // SAFETY: offset is guaranteed to be in bounds
        unsafe { core::ptr::read_volatile(VGA_BUFFER.wrapping_add(offset)) }
    }

    fn clear(&mut self, fill_color: u8) {
        // SAFETY: fills the VGA buffer only, which is semantically owned by self
        unsafe {
            // memset(buffer, fill_color << 8, sz);
            rep_stosw(
                VGA_BUFFER as *mut u16,
                (fill_color as u16) << 8,
                VGA_BUFFER_SIZE,
            );
        }
    }

    /// UB if offset goes out of bounds
    unsafe fn shift(&mut self, offset: isize, fill_color: u8) {
        if offset == 0 { return; }

        let offset_abs = offset.unsigned_abs();

        // SAFETY: Assuming offset is in bounds, it modifies the VGA buffer only, which is semantically owned by self
        unsafe {
            if offset > 0 {
                // memcpy(buffer+sz-1, buffer+sz-1 - offset_abs, sz - offset_abs);
                // reversed because it would clobber src otherwise
                rep_movsw_reversed(
                    VGA_BUFFER.wrapping_add(VGA_BUFFER_SIZE-1 - offset_abs) as *mut u16,
                    VGA_BUFFER.wrapping_add(VGA_BUFFER_SIZE-1) as *mut u16,
                    VGA_BUFFER_SIZE - offset_abs,
                );

                // memset(buffer, fill_color << 8, offset_abs);
                // fill blank
                rep_stosw(
                    VGA_BUFFER as *mut u16,
                    (fill_color as u16) << 8,
                    offset_abs,
                );
            } else {
                // memcpy(buffer + offset_abs, buffer, sz - offset_abs);
                rep_movsw(
                    VGA_BUFFER.wrapping_add(offset_abs) as *mut u16,
                    VGA_BUFFER as *mut u16,
                    VGA_BUFFER_SIZE - offset_abs,
                );

                // memset(buffer+sz - offset_abs, fill_color << 8, offset_abs);
                // fill blank
                rep_stosw(
                    VGA_BUFFER.wrapping_add(VGA_BUFFER_SIZE - offset_abs) as *mut u16,
                    (fill_color as u16) << 8,
                    offset_abs,
                );
            }
        }
    }

    fn enable_cursor(&mut self) {
        // SAFETY: check VGA hardware specs
        unsafe {
            // Register address: 0x0A (Cursor Start Register)
            // Register data: clear bit 5 (Disable Cursor)
            vga_readwrite(VGA_REG_CURSOR_START, |v| v & 0b11011111);
        }
    }
    
    fn disable_cursor(&mut self) {
        // SAFETY: check VGA hardware specs
        unsafe {
            // Register address: 0x0A (Cursor Start Register)
            // Register data: set bit 5 (Disable Cursor)
            vga_readwrite(VGA_REG_CURSOR_START, |v| v | 0b00100000);
        }
    }
    
    fn move_cursor(&mut self, pos: u16) {
        // SAFETY: check VGA hardware specs
        unsafe {
            // Register address: 0x0F (Cursor Location Low Register)
            // Register data: the low byte of pos
            vga_write(VGA_REG_CURSOR_LOCATION_LOW, pos as u8);
            
            // Register address: 0x0E (Cursor Location High Register)
            // Register data: the high byte of pos
            vga_write(VGA_REG_CURSOR_LOCATION_HIGH, (pos >> 8) as u8);
        }
    }
}

use core::fmt::Write;
use crate::io::tty::Tty;

#[derive(Debug)]
pub struct VgaTty {
    vga: VgaTextMode,
    cursor: usize,
    color: u8,
    sync_vga_cursor: bool,

    // the last element is used for scrolling
    line_length: [u8; VGA_HEIGHT+1],
}

impl VgaTty {
    pub const fn new(vga: VgaTextMode) -> Self {
        Self {
            vga,
            cursor: 0,
            color: 0x0f,
            sync_vga_cursor: true,
            line_length: [0; VGA_HEIGHT+1],
        }
    }

    pub const fn set_color(&mut self, color: u8) {
        self.color = color;
    }
    
    pub const fn sync_vga_cursor(&mut self, value: bool) {
        self.sync_vga_cursor = value;
    }
    
    pub fn seek(&mut self, cursor: usize) {
        assert!(cursor < VGA_BUFFER_SIZE);

        self.cursor = cursor;
        self.update_vga_cursor();
    }

    pub fn clear(&mut self) {
        self.vga.clear(self.color);
    }

    pub fn write_byte_keep_vga_cursor(&mut self, b: u8) -> core::fmt::Result {
        match b {
            b'\n' => {
                let prv_cursor = self.cursor;
                // +1 required for a strict next multiple (e.g. at 2*VGA_WIDTH, the next line is 3*VGA_WIDTH)
                self.cursor = (self.cursor+1).next_multiple_of(VGA_WIDTH);

                // for i in prv_cursor..self.cursor {
                //     unsafe { self.write_byte_raw(b' ', i) }
                // }
            },
            b'\x08' => {
                self.backspace()?;
                self.line_length[self.cursor / VGA_WIDTH] = (self.cursor % VGA_WIDTH) as u8;
            },
            _ => {
                unsafe { self.write_byte_raw(b, self.cursor); }
                self.line_length[self.cursor / VGA_WIDTH] = (self.cursor % VGA_WIDTH) as u8;
                self.cursor += 1;
            },
        }
        
        if self.cursor >= VGA_BUFFER_SIZE {
            self.scroll(1);
        }

        Ok(())
    }

    pub fn scroll(&mut self, lines: isize) {
        if lines == 0 { return; }

        const VGA_HEIGHT_SIGNED: isize = VGA_HEIGHT as isize;
        let lines_clamped = lines.clamp(-VGA_HEIGHT_SIGNED, VGA_HEIGHT_SIGNED);

        unsafe { self.vga.shift(-lines_clamped * (VGA_WIDTH as isize), self.color); }
        self.cursor = self.cursor.saturating_add_signed(-lines_clamped * (VGA_WIDTH as isize));
        
        let abs_lines_clamped = lines_clamped.unsigned_abs();
        if lines_clamped > 0 {
            self.line_length.copy_within(abs_lines_clamped.., 0);
            self.line_length[VGA_HEIGHT-abs_lines_clamped..].fill(0);
        } else {
            self.line_length.copy_within(..VGA_HEIGHT-abs_lines_clamped, abs_lines_clamped);
            self.line_length[..abs_lines_clamped].fill(0);
        }
    }

    pub fn backspace(&mut self) -> core::fmt::Result {
        if self.cursor == 0 { return Err(core::fmt::Error {}); }

        let cursor_line = self.cursor / VGA_WIDTH;
        if self.cursor.is_multiple_of(VGA_WIDTH) {
            self.cursor = (cursor_line-1)*VGA_WIDTH + (self.line_length[cursor_line-1] as usize);
        } else {
            self.cursor -= 1;
        }
        unsafe { self.write_byte_raw(0, self.cursor); }

        self.update_vga_cursor();
        Ok(())
    }

    fn update_vga_cursor(&mut self) {
        if self.sync_vga_cursor { self.vga.move_cursor(self.cursor as u16); }
    }

    unsafe fn write_byte_raw(&mut self, b: u8, idx: usize) {
        unsafe { self.vga.write_unchecked(idx, VgaEntry::new(b, self.color)); }
    }
}

impl Tty for VgaTty {
    fn write_byte(&mut self, b: u8) -> core::fmt::Result {
        self.write_byte_keep_vga_cursor(b)?;
        self.update_vga_cursor();
        Ok(())
    }
}

impl Write for VgaTty {
    fn write_str(&mut self, s: &str) -> core::fmt::Result {
        let mut res = Ok(());

        for b in s.bytes() {
            res = self.write_byte_keep_vga_cursor(b);
            if res.is_err() { break; }
        }
        self.update_vga_cursor();
        
        res
    }
}

pub fn lemmetestsomething(tty: &mut VgaTty) {
    // crate::arch::x86_64::ps2::test();
    // textmode.write_entry(0, VgaEntry::new(b'!', 0x0f));
    writeln!(tty, "asdfasdfasdf\nHello!\nWorld!").unwrap();
    tty.vga.disable_cursor();
    tty.vga.enable_cursor();
    // tty.vga.move_cursor(0);

    // unsafe { dump_and_halt(1, 2, 3, 4); }
    let mut i = 0;
    for _ in 0..10 {
        write!(tty, "{}\n", i).unwrap();
        i += 1;
        for _ in 0..300000 {
            unsafe { nop(); }
        }
        // break;
    }
}

use crate::utils::sync::{SpinLock, SpinLazyLock, UnsafeSync};

// pub static TTY: LazyLock<SpinLock<VgaTty>> = LazyLock::new(|| SpinLock::new(VgaTty::new(VgaTextMode {})));
// pub static AAA: LazyCel
pub static TTY_UNLOCKED: UnsafeSync<VgaTty> = {
    let mut tty = VgaTty::new(VgaTextMode { _buffer: PhantomData });
    tty.set_color(0x4f);
    tty.sync_vga_cursor(false);
    UnsafeSync::new(tty)
};