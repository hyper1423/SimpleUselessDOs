use core::mem::ManuallyDrop;
use core::sync::atomic::AtomicBool;
use core::cell::UnsafeCell;
use core::ops::{Deref, DerefMut, Drop};
use core::sync::atomic::Ordering;

pub struct SpinLock<T> {
    inner: UnsafeCell<T>,
    lock: AtomicBool
}

unsafe impl<T> Sync for SpinLock<T> {}
unsafe impl<T> Send for SpinLock<T> {}

impl<T> SpinLock<T> {
    pub const fn new(inner: T) -> Self {
        Self {
            inner: UnsafeCell::new(inner),
            lock: AtomicBool::new(false)
        }
    }

    pub fn lock(&self) -> LockGuard<'_, T> {
        loop {
            if !self.lock.swap(true, Ordering::Acquire) { break; }
        }
        LockGuard {
            inner: &self.inner,
            lock: &self.lock
        }
    }

    pub fn try_lock(&self) -> Result<LockGuard<'_, T>, ()> {
        if !self.lock.swap(true, Ordering::Acquire) {
            Ok(LockGuard {
                inner: &self.inner,
                lock: &self.lock
            })
        } else {
            Err(())
        }
    }
}

pub struct LockGuard<'a, T> {
    inner: &'a UnsafeCell<T>,
    lock: &'a AtomicBool
}

impl<T> Deref for LockGuard<'_, T> {
    type Target = T;

    fn deref(&self) -> &Self::Target {
        unsafe { & *self.inner.get() }
    }
}

impl<T> DerefMut for LockGuard<'_, T> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        unsafe { &mut *self.inner.get() }
    }
}

impl<T> Drop for LockGuard<'_, T> {
    fn drop(&mut self) {
        // Release: complete everything before this op
        self.lock.store(false, Ordering::Release);
    }
}

// --------------------

pub struct SpinOnce {
    called: AtomicBool,
    completed: AtomicBool
}

impl SpinOnce {
    pub const fn new() -> Self { Self {
        called: AtomicBool::new(false),
        completed: AtomicBool::new(false),
    } }

    pub fn call_once<F: FnOnce()>(&self, f: F) {
        if !self.called.swap(true, Ordering::Relaxed) {
            f();
            self.completed.store(true, Ordering::Release);
        } else {
            while !self.is_completed() {}
        }
    }

    pub fn is_completed(&self) -> bool {
        self.completed.load(Ordering::Acquire)
    }

    pub fn wait(&self) {
        while !self.completed.load(Ordering::Acquire) {}
    }
}

unsafe impl Sync for SpinOnce {}
unsafe impl Send for SpinOnce {}

// extern crate std;
// use std::sync::Once;

// --------------------

union ValueOrInitializer<T, F> {
    value: ManuallyDrop<T>,
    initializer: ManuallyDrop<F>,
}

pub struct LazyLock<T, F = fn() -> T> {
    once: SpinOnce,
    inner: UnsafeCell<ValueOrInitializer<T, F>>
}

impl<T, F: FnOnce() -> T> LazyLock<T, F> {
    pub const fn new(f: F) -> Self {
        Self {
            once: SpinOnce::new(),
            inner: UnsafeCell::new(ValueOrInitializer { initializer: ManuallyDrop::new(f) })
        }
    }

    pub fn force(&self) -> &T {
        self.init_once();
        unsafe { (*self.inner.get()).value.deref() }
    }

    pub fn force_mut(&mut self) -> &mut T {
        self.init_once();
        unsafe { (*self.inner.get()).value.deref_mut() }
    }

    pub fn get(&self) -> Option<&T> {
        if self.once.is_completed() {
            Some(unsafe { (*self.inner.get()).value.deref() })
        } else {
            None
        }
    }

    pub fn get_mut(&self) -> Option<&T> {
        if self.once.is_completed() {
            Some(unsafe { (*self.inner.get()).value.deref_mut() })
        } else {
            None
        }
    }

    fn init_once(&self) {
        self.once.call_once(|| {
            let value_or_init = unsafe { &mut *self.inner.get() };
            let f: F = unsafe { ManuallyDrop::take(&mut value_or_init.initializer) };
            value_or_init.value = ManuallyDrop::new(f());
        });
    }
}

impl<T, F> Drop for LazyLock<T, F> {
    fn drop(&mut self) {
        if self.once.is_completed() {
            unsafe { ManuallyDrop::drop(&mut self.inner.get_mut().value) }
        } else {
            unsafe { ManuallyDrop::drop(&mut self.inner.get_mut().initializer) }
        }
    }
}

impl<T, F: FnOnce() -> T> Deref for LazyLock<T, F> {
    type Target = T;

    fn deref(&self) -> &Self::Target {
        self.force()
    }
}

impl<T, F: FnOnce() -> T> DerefMut for LazyLock<T, F> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        self.force_mut()
    }
}

// --------------------

pub struct UnsafeSync<T> {
    inner: UnsafeCell<T>
}

impl<T> UnsafeSync<T> {
    pub const fn new(value: T) -> Self {
        Self { inner: UnsafeCell::new(value) }
    }

    pub fn get(&self) -> *mut T { self.inner.get() }
    pub fn get_cell(&self) -> &UnsafeCell<T> { &self.inner }
}

unsafe impl<T: Sync> Sync for UnsafeSync<T> {}