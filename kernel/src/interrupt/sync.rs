use core::ops::{Deref, DerefMut};

use crate::utils::sync::{LockGuard, SpinLock};
use crate::arch::current::sync::IrqGuardInner;

#[derive(Debug)]
pub struct IrqGuard<T = ()> {
    value: T,
    _guard: IrqGuardInner,
}

impl<T> IrqGuard<T> {
    pub fn new_with(f: impl FnOnce() -> T) -> Self {
        let guard = IrqGuardInner::new();
        Self { value: f(), _guard: guard }
    }
}
impl IrqGuard<()> {
    pub fn new() -> Self {
        Self { value: (), _guard: IrqGuardInner::new() }
    }
}

impl<T> DerefMut for IrqGuard<T> {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.value }
}

impl<T> Deref for IrqGuard<T> {
    type Target = T;

    fn deref(&self) -> &Self::Target { &self.value }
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
