use core::fmt::Write;

pub trait Teletypewriter : Write {
    fn write_byte(&mut self, b: u8) -> core::fmt::Result;
}