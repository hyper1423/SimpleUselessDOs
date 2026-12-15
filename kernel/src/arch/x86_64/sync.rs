use core::ops::{Deref, DerefMut};

use crate::{arch::x86_64::{asm::{FlagBit::If, bit_of_flag, cli, read_rflags, sti}, cpu::{current_cpu, current_cpu_irq_unlocked}}, io::log, utils::sync::{LockGuard, SpinLock}};

fn irq_inc() {
    // disable preemption

    cli();

    // Avoid recursion by not locking IRQ (this is fine because we cli'd)
    current_cpu_irq_unlocked().irq_guard_cnt += 1;

    // enable preemption
}

unsafe fn irq_dec() {
    // disable preemption

    // Avoid recursion by not locking IRQ
    // the caller ensures irq_dec is never called while sti
    let mut cpu = current_cpu_irq_unlocked();
    cpu.irq_guard_cnt -= 1;
    let should_sti = cpu.irq_guard_cnt == 0 && cpu.irq_enabled;

    // drop CPU before sti, so we don't end up locking the CPU when
    // an interrupt fires right after sti
    drop(cpu);

    if should_sti {
        // SAFETY: upheld by caller
        unsafe { sti(); }
    }

    // enable preemption
}

#[derive(Debug)]
pub struct IrqGuardInner { _priv: () }

impl IrqGuardInner {
    pub fn new() -> Self {
        irq_inc();
        Self { _priv: () }
    }
}

impl Drop for IrqGuardInner {
    fn drop(&mut self) {
        unsafe { irq_dec(); }
    }
}