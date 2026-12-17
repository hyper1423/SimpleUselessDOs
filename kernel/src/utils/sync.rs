/// Most of these are transcribed from the std crate

use core::marker::PhantomData;
use core::mem::{ManuallyDrop, MaybeUninit};
use core::sync::atomic::AtomicBool;
use core::cell::UnsafeCell;
use core::ops::{Deref, DerefMut, Drop};
use core::sync::atomic::Ordering;

macro_rules! reentrance {
    ($self:expr) => {{
        unimplemented!("Reentrance detected! self = {:#?}", core::any::type_name_of_val($self));
    }};
}

// --------------------

#[derive(Debug)]
pub struct SpinLock<T: ?Sized> {
    lock: AtomicBool,
    inner: UnsafeCell<T>,
}

// For explanations see this
// https://doc.rust-lang.org/std/sync/struct.Mutex.html#impl-Send-for-Mutex%3CT%3E
unsafe impl<T: ?Sized + Send> Send for SpinLock<T> {}
unsafe impl<T: ?Sized + Send> Sync for SpinLock<T> {}

impl<T> SpinLock<T> {
    pub const fn new(inner: T) -> Self {
        Self {
            inner: UnsafeCell::new(inner),
            lock: AtomicBool::new(false)
        }
    }
}

impl<T: ?Sized> SpinLock<T> {
    pub fn lock(&self) -> LockGuard<'_, T> {
        while self.lock.swap(true, Ordering::Acquire) {
            reentrance!(self);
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
            reentrance!(self);
            Err(())
        }
    }
}

#[derive(Debug)]
pub struct LockGuard<'a, T: ?Sized> {
    inner: &'a UnsafeCell<T>,
    lock: &'a AtomicBool
}

impl<T: ?Sized> Deref for LockGuard<'_, T> {
    type Target = T;

    fn deref(&self) -> &Self::Target {
        unsafe { &*self.inner.get() }
    }
}

impl<T: ?Sized> DerefMut for LockGuard<'_, T> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        unsafe { &mut *self.inner.get() }
    }
}

impl<T: ?Sized> Drop for LockGuard<'_, T> {
    fn drop(&mut self) {
        // Release: complete everything before this op
        self.lock.store(false, Ordering::Release);
    }
}

// --------------------

#[derive(Debug)]
pub struct SpinOnce {
    called: AtomicBool,
    completed: AtomicBool
}

impl SpinOnce {
    pub const fn new() -> Self {
        Self {
            called: AtomicBool::new(false),
            completed: AtomicBool::new(false),
        }
    }
    pub const fn new_complete() -> Self {
        Self {
            called: AtomicBool::new(true),
            completed: AtomicBool::new(true),
        }
    }

    pub fn call_once<F: FnOnce()>(&self, f: F) {
        if !self.called.swap(true, Ordering::Relaxed) {
            f();
            self.completed.store(true, Ordering::Release);
        } else {
            self.wait();
        }
    }

    pub fn is_completed(&self) -> bool {
        self.completed.load(Ordering::Acquire)
    }

    pub fn wait(&self) {
        while !self.completed.load(Ordering::Acquire) {
            reentrance!(self);
        }
    }
}

unsafe impl Sync for SpinOnce {}
unsafe impl Send for SpinOnce {}

// --------------------

#[derive(Debug)]
pub struct SpinOnceLock<T> {
    once: SpinOnce,
    value: UnsafeCell<MaybeUninit<T>>,
    _marker: PhantomData<T>,
}

impl<T> SpinOnceLock<T> {
    pub const fn new() -> Self {
        Self {
            once: SpinOnce::new(),
            value: UnsafeCell::new(MaybeUninit::uninit()),
            _marker: PhantomData,
        }
    }

    pub const fn new_init(init_value: T) -> Self {
        Self {
            once: SpinOnce::new_complete(),
            value: UnsafeCell::new(MaybeUninit::new(init_value)),
            _marker: PhantomData,
        }
    }

    /// Get ref or give up if uninit
    pub fn get(&self) -> Option<&T> {
        if self.is_init() {
            // SAFETY: is initialized
            Some(unsafe { self.get_unchecked() })
        } else {
            None
        }
    }
    /// Get mutable ref or give up if uninit
    pub fn get_mut(&mut self) -> Option<&mut T> {
        if self.is_init_mut() {
            // SAFETY: is initialized and &mut self is exclusive
            Some(unsafe { self.get_unchecked_mut() })
        } else {
            None
        }
    }

    /// Take the value and reset the state to uninitialized
    pub fn take(&mut self) -> Option<T> {
        if self.is_init_mut() {
            self.once = SpinOnce::new();
            // SAFETY: it's initialized by the if-statement
            //  and self.once is reset, preventing double read
            unsafe { Some(self.value.get_mut().assume_init_read() )}
        } else { None }
    }

    /// Take but consume self
    pub fn into_inner(mut self) -> Option<T> {
        self.take()
    }

    pub fn set(&self, value: T) -> Result<(), T> {
        if self.is_init() {
            Err(value)
        } else {
            self.get_or_init(|| value);
            Ok(())
        }
    }

    pub fn get_or_init<F>(&self, f: F) -> &T
    where
        F: FnOnce() -> T
    {
        // Holy f*** never say never
        self.initialize(|| Ok::<T, !>(f()));
        unsafe { self.get_unchecked() }
    }

    fn initialize<F, E>(&self, f: F) -> Result<(), E> 
    where
        F: FnOnce() -> Result<T, E>
    {
        let mut res = Ok(());

        self.once.call_once(|| {
            match f() {
                // SAFETY: v is valid, and we bypass get_mut() by raw pointers (interior mutability)
                Ok(v) => unsafe { (&mut *self.value.get()).write(v); }
                Err(e) => { res = Err(e); }
            }
        });

        res
    }
    
    /// Just get it
    pub unsafe fn get_unchecked(&self) -> &T {
        // SAFETY: congrats you've just beaten up safety
        unsafe { (&*self.value.get()).assume_init_ref() }
    }
    /// Just get it mutably
    pub unsafe fn get_unchecked_mut(&mut self) -> &mut T {
        // SAFETY: congrats you've just beaten up safety even harder
        unsafe { self.value.get_mut().assume_init_mut() }
    }

    fn is_init(&self) -> bool { self.once.is_completed() }
    fn is_init_mut(&mut self) -> bool {
        // no difference for spinlock I think
        self.is_init()
    }
}

impl<T> Drop for SpinOnceLock<T> {
    fn drop(&mut self) {
        if self.is_init_mut() {
            // SAFETY: the value is init, and we need to drop it
            unsafe { self.value.get_mut().assume_init_drop(); }
        }
    }
}

unsafe impl<T: Sync + Send> Sync for SpinOnceLock<T> {}
unsafe impl<T: Send> Send for SpinOnceLock<T> {}

// --------------------

union ValueOrInitializer<T, F> {
    value: ManuallyDrop<T>,
    initializer: ManuallyDrop<F>,
}

#[derive(Debug)]
pub struct SpinLazyLock<T, F = fn() -> T> {
    once: SpinOnce,
    inner: UnsafeCell<ValueOrInitializer<T, F>>
}

impl<T, F: FnOnce() -> T> SpinLazyLock<T, F> {
    pub const fn new(f: F) -> Self {
        Self {
            once: SpinOnce::new(),
            inner: UnsafeCell::new(ValueOrInitializer { initializer: ManuallyDrop::new(f) })
        }
    }

    pub fn force(this: &Self) -> &T {
        this.init_once();
        // SAFETY: we just init'd it
        unsafe { (&*this.inner.get()).value.deref() }
    }
    
    pub fn force_mut(this: &mut Self) -> &mut T {
        this.init_once();
        // SAFETY: we just init'd it
        unsafe { (&mut *this.inner.get()).value.deref_mut() }
    }

    pub fn get(this: &Self) -> Option<&T> {
        if this.once.is_completed() {
            // SAFETY: behind if init
            Some(unsafe { (&*this.inner.get()).value.deref() })
        } else {
            None
        }
    }

    pub fn get_mut(this: &Self) -> Option<&T> {
        if this.once.is_completed() {
            // SAFETY: behind if init
            Some(unsafe { (&mut *this.inner.get()).value.deref_mut() })
        } else {
            None
        }
    }

    fn init_once(&self) {
        self.once.call_once(|| {
            // SAFETY: value_or_init has an initializer
            unsafe {
                let value_or_init = &mut *self.inner.get();
                let f: F = ManuallyDrop::take(&mut value_or_init.initializer);
                value_or_init.value = ManuallyDrop::new(f());
            }
        });
    }
}

impl<T, F> Drop for SpinLazyLock<T, F> {
    fn drop(&mut self) {
        if self.once.is_completed() {
            // SAFETY: has a value if completed
            unsafe { ManuallyDrop::drop(&mut self.inner.get_mut().value) }
        } else {
            // SAFETY: has an initializer if not
            unsafe { ManuallyDrop::drop(&mut self.inner.get_mut().initializer) }
        }
    }
}

impl<T, F: FnOnce() -> T> Deref for SpinLazyLock<T, F> {
    type Target = T;

    fn deref(&self) -> &Self::Target {
        Self::force(self)
    }
}

impl<T, F: FnOnce() -> T> DerefMut for SpinLazyLock<T, F> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        Self::force_mut(self)
    }
}

unsafe impl<T: Sync + Send, F> Send for SpinLazyLock<T, F> {}
unsafe impl<T: Sync, F> Sync for SpinLazyLock<T, F> {}

// --------------------

#[derive(Debug)]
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

unsafe impl<T> Sync for UnsafeSync<T> {}


macro_rules! take_once {
    ($T:ty, $value:expr) => {
        
        impl $T {
            pub fn take() -> Option<Self> {
                use crate::utils::sync::SpinOnce;
                
                static INIT: SpinOnce = SpinOnce::new();

                let mut value = None;
                INIT.call_once(|| {
                    value = Some($value);
                });
                value
            }
        }
    };
}

pub(crate) use take_once;