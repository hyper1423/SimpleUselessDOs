use core::ops::{Deref, DerefMut};

use crate::{arch::x86_64::{asm::{FlagBit::If, bit_of_flag, cli, read_rflags, sti}, cpu::{current_cpu, current_cpu_irq_unlocked}}, utils::sync::{LockGuard, SpinLock}};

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
pub struct IrqGuard { _priv: () }

impl IrqGuard {
    pub fn new() -> Self {
        irq_inc();
        Self { _priv: () }
    }
}

impl Drop for IrqGuard {
    fn drop(&mut self) {
        unsafe { irq_dec(); }
    }
}

#[derive(Debug)]
pub struct IrqLockGuard<'a, T: ?Sized> {
    inner: LockGuard<'a, T>,
    _irq: IrqGuard,
}

impl<T: ?Sized> DerefMut for IrqLockGuard<'_, T> {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.inner }
}

impl<'a, T: ?Sized> Deref for IrqLockGuard<'a, T> {
    type Target = <LockGuard::<'a, T> as Deref>::Target;

    fn deref(&self) -> &Self::Target { &self.inner }
}

impl<'a, T: ?Sized> IrqLockGuard<'a, T> {
    pub fn lock_and_upgrade(lock: &'a SpinLock<T>) -> Self {
        let irq = IrqGuard::new();
        Self { inner: lock.lock(), _irq: irq }
    }
}

#[derive(Debug)]
pub struct IrqSpinLock<T: ?Sized> {
    inner: SpinLock<T>
}

impl<T> IrqSpinLock<T> {
    pub const fn new(inner: T) -> Self {
        Self { inner: SpinLock::new(inner) }
    }
}

impl<T: ?Sized> IrqSpinLock<T> {
    pub fn lock(&self) -> IrqLockGuard<'_, T> {
        let irq = IrqGuard::new();
        self.lock_with(irq)
    }

    pub fn try_lock(&self) -> Result<IrqLockGuard<'_, T>, ()> {
        let int = IrqGuard::new();
        Ok(IrqLockGuard {
            inner: self.inner.try_lock()?,
            _irq: int,
        })
    }

    pub fn lock_with(&self, guard: IrqGuard) -> IrqLockGuard<'_, T> {
        IrqLockGuard {
            inner: self.inner.lock(),
            _irq: guard,
        }
    }
    
    pub fn try_lock_with(&self, _guard: IrqGuard) -> Result<IrqLockGuard<'_, T>, ()> {
        todo!("nope")
    }
}
