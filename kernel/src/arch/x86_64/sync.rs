use core::ops::{Deref, DerefMut};

use crate::arch::x86_64::{asm::{FlagBit::If, bit_of_flag, cli, read_rflags, sti}, cpu::get_current_cpu};

pub fn increment_guard() {
    let mut cpu = get_current_cpu();
    if cpu.int_guard_cnt == 0 {
        cli();
    }
    cpu.int_guard_cnt += 1;

}
pub unsafe fn decrement_guard() {
    let mut cpu = get_current_cpu();
    cpu.int_guard_cnt -= 1;
    let should_sti = cpu.int_guard_cnt == 0 && cpu.int_enabled;

    // drop CPU before sti, so we don't end up locking the CPU when
    // an interrupt fires right after sti
    drop(cpu);

    if should_sti {
        // SAFETY: upheld by caller
        unsafe { sti(); }
    }
}

#[derive(Debug)]
pub struct IntGuard { _priv: () }

impl IntGuard {
    pub fn new() -> Self {
        increment_guard();
        Self { _priv: () }
    }
}

impl Drop for IntGuard {
    fn drop(&mut self) {
        unsafe { decrement_guard(); }
    }
}
