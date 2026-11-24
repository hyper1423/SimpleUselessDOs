use core::fmt::Write;

use crate::utils::sync::SpinLazyLock;
use crate::arch::default;

pub trait Tty : Write {
    fn write_byte(&mut self, b: u8) -> core::fmt::Result;
}