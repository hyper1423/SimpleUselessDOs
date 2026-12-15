use core::{alloc::Layout, cell::UnsafeCell, marker::PhantomData, mem::{ManuallyDrop, MaybeUninit, align_of_val_raw, offset_of}, ops::{Deref, DerefMut}, ptr::{self, NonNull}, sync::atomic::{self, AtomicUsize, Ordering::{Acquire, Relaxed, Release}}};

#[derive(Debug)]
pub struct FixedBox<T: ?Sized> {
    ptr: NonNull<T>,
    _data: PhantomData<T>,
}

impl<T> FixedBox<T> {
    pub unsafe fn new(ptr: *mut T, value: T) -> Self {
        // SAFETY: surely the ptr is aligned and not dangling, right caller?
        unsafe {
            ptr.write(value);
            Self::from_raw(ptr)
        }
    }

    pub fn into_inner(b: Self) -> T {
        let b = ManuallyDrop::new(b);
        // SAFETY: self.ptr is valid while FixedBox exists
        unsafe { b.ptr.read() }
    }
}

impl<T: ?Sized> FixedBox<T> {
    pub unsafe fn from_non_null(ptr: NonNull<T>) -> Self {
        Self {
            ptr,
            _data: PhantomData
        }
    }
    pub fn into_non_null(b: Self) -> NonNull<T> {
        // the pointer is used by the caller; make sure it's not destructed
        let b = ManuallyDrop::new(b);
        b.ptr
    }

    pub unsafe fn from_raw(ptr: *mut T) -> Self {
        Self {
            ptr: NonNull::new(ptr).expect("NullPointerException"),
            _data: PhantomData
        }
    }
    
    /// Would leak memory if not reconstructed via from_raw
    #[must_use = "May leak memory"]
    pub fn into_raw(b: Self) -> *mut T {
        // the pointer is used by the caller; make sure it's not destructed
        let b = ManuallyDrop::new(b);
        b.ptr.as_ptr()
    }
}

impl<T: ?Sized> Deref for FixedBox<T> {
    type Target = T;

    fn deref(&self) -> &Self::Target {
        // SAFETY: self.ptr is valid while FixedBox exists
        unsafe { self.ptr.as_ref() }
    }
}

impl<T: ?Sized> DerefMut for FixedBox<T> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        // SAFETY: self.ptr is valid while FixedBox exists
        unsafe { self.ptr.as_mut() }
    }
}

impl<T: ?Sized> Drop for FixedBox<T> {
    fn drop(&mut self) {
        // SAFETY: self.ptr is valid while FixedBox exists
        unsafe { self.ptr.drop_in_place(); }
        // uh oh now it doesn't
    }
}

/// A stable workaround for CoerceUnsized
macro_rules! unsize {
    ($ptr:expr, $T:ident) => {{
        // https://doc.rust-lang.org/stable/reference/expressions.html#expression-attributes
        #[allow(unused_unsafe)]
        // SAFETY: extracted NonNull is immediately put into another box
        unsafe {
            // let rustc coerce
            $T::from_raw($T::into_raw($ptr))
        }
    }};
}

pub(crate) use unsize;

use crate::utils::sync::UnsafeSync;

/// Arcnights!
#[derive(Debug)]
pub struct FixedArc<T: ?Sized> {
    ptr: NonNull<ArcInner<T>>,
    _marker: PhantomData<ArcInner<T>>,
}

#[derive(Debug)]
#[repr(C)] // this is needed to calculate offset of data
pub struct ArcInner<T: ?Sized> {
    strong: AtomicUsize,
    weak: AtomicUsize,
    data: T,
}

impl<T> FixedArc<T> {
    pub unsafe fn new(ptr: *mut MaybeUninit<ArcInner<T>>, value: T) -> Self {
        // SAFETY: surely the ptr is aligned and not dangling, right caller?
        unsafe {
            // panic!();
            // dump_and_halt(0, 1, 2, 3);
            let res = (*ptr).write(ArcInner {
                strong: AtomicUsize::new(0),
                weak: AtomicUsize::new(0),
                data: value,
            });
            let non_null = NonNull::new(res).expect("NullPointerException");
            Self {
                ptr: non_null,
                _marker: PhantomData
            }
        }
    }

    pub fn into_inner(this: Self) -> Option<T> {
        let mut this = ManuallyDrop::new(this);

        // See ::drop() for more info
        if this.inner().strong.fetch_sub(1, Release) != 1 { return None; }
        atomic::fence(Acquire);

        Some(unsafe { ptr::read(Self::get_mut_unchecked(&mut this)) })
    }
}

impl<T: ?Sized> FixedArc<T> {
    pub fn as_ptr(this: &Self) -> *const T {
        let ptr = this.ptr.as_ptr();
        // SAFETY: I honestly don't understand what std is yapping about,
        // but pointer provenance blah blah requires a &raw mut
        unsafe { &raw mut (*ptr).data }
    }

    /// May leak memory if not reconstructed via from_raw
    #[must_use = "May leak memory"]
    pub fn into_raw(this: Self) -> *const T {
        let this = ManuallyDrop::new(this);
        Self::as_ptr(&this)
    }

    pub unsafe fn from_raw(ptr: *const T) -> Self {
        // SAFETY: upheld by caller
        unsafe {
            let ptr = Self::calc_inner_base(ptr) as *mut ArcInner<T>;
            Self { ptr: NonNull::new_unchecked(ptr), _marker: PhantomData }
        }
    }

    pub unsafe fn get_mut_unchecked(this: &mut Self) -> &mut T {
        // SAFETY: upheld by caller
        // VERY VERY important, we use as_ptr() here because there may still be a Weak pointer
        // lying around, and thus an as_mut() intermediate violates aliasing rules, instant UB
        unsafe { &mut (*this.ptr.as_ptr()).data }
    }

    fn inner(&self) -> &ArcInner<T> {
        // SAFETY: Still Alive ft. Ellen McLain
        unsafe { self.ptr.as_ref() }
    }

    unsafe fn drop_slow(&mut self) {
        // SAFETY: upheld by caller
        unsafe { ptr::drop_in_place(Self::get_mut_unchecked(self)); }
    }

    // Calculate *ArcInner<T> from its data pointer
    unsafe fn calc_inner_base(ptr: *const T) -> *const ArcInner<T> {
        // Rust specification guarantees repr(C) to pad as less as possible
        // () has size 0, alignment 1 (i.e. no padding)
        // This means we can obtain the offset of data by appending the padding of T
        let unaligned = offset_of!(ArcInner<()>, data);

        // SAFETY: the size of ArcInner<T> won't exceed isize::MAX
        // unless you try to intentionally break things (please don't)
        let aligned = unaligned.next_multiple_of(unsafe { align_of_val_raw(ptr) });

        // SAFETY: upheld by caller: ptr is a valid pointer (>= aligned)
        unsafe { ptr.byte_sub(aligned) as *const ArcInner<T> }
    }
}

impl<T: ?Sized> Clone for FixedArc<T> {
    fn clone(&self) -> Self {
        // increment can be Relaxed
        // for more info, check Rust std implementation
        self.inner().strong.fetch_add(1, Relaxed);
        // And yes, this may overflow, but you know what, I don't care!
        
        Self { ptr: self.ptr.clone(), _marker: PhantomData }
    }
}

impl<T: ?Sized> Deref for FixedArc<T> {
    type Target = T;

    fn deref(&self) -> &Self::Target {
        &self.inner().data
    }
}

impl<T: ?Sized> Drop for FixedArc<T> {
    fn drop(&mut self) {
        // If it were previously >1, then it's yet to be dropped
        // If it were previously =1, then self is the only owner, and dropping it would drop the internal value
        if self.inner().strong.fetch_sub(1, Release) != 1 { return; }
        // At this point, it's generally impossible for this to race with
        // Clone::clone(), because self is the exclusive holder of the value.
        // Though, upgrading a Weak is still a genuine race condition which is
        // handled separately by a Compare-and-Swap.

        // Synchronize with all operations done before the Release
        // Disallow all reorderings from the future to the past
        atomic::fence(Acquire);

        // SAFETY: can now drop here
        unsafe { self.drop_slow(); }
    }
}

unsafe impl<T: ?Sized + Send> Send for FixedArc<T> {}
unsafe impl<T: ?Sized + Send + Sync> Sync for FixedArc<T> {}


/// A utility for maybe owned values. For example, the bootloader-supplied GDT is Borrowed,
/// but it may as well as be Owned by providing an owned pointer to a different one.
#[derive(Debug)]
pub enum MaybeOwned<'a, P: Deref> {
    Borrowed(&'a P::Target),
    Owned(P),
}

impl<P: Deref + Clone> Clone for MaybeOwned<'_, P> {
    fn clone(&self) -> Self {
        match self {
            Self::Borrowed(borrow) => Self::Borrowed(borrow),
            Self::Owned(ptr) => Self::Owned(ptr.clone()),
        }
    }
}

impl<P: Deref> Deref for MaybeOwned<'_, P> {
    type Target = P::Target;

    fn deref(&self) -> &Self::Target {
        match self {
            Self::Borrowed(borrow) => borrow,
            Self::Owned(ptr) => ptr.deref(),
        }
    }
}

// macro_rules! static_arc {
//     (static $name:ident : $T:ty = $v:expr => $fnname:ident;) => {
//         // use core::mem::MaybeUninit;
//         static $name: core::mem::MaybeUninit<$T> = core::mem::MaybeUninit::uninit();
//         fn $fnname() -> FixedArc<
//     };
// }

// static_arc! {
//     static ASDF: i32 = 0 => arccc;
// }

#[macro_export]
macro_rules! leak_to_static {
    ($T:ty, $v:expr) => {{
        use core::mem::MaybeUninit;
        use $crate::utils::sync::UnsafeSync;

        let v = $v;

        static _STORE: UnsafeSync<MaybeUninit<$T>> = UnsafeSync::new(MaybeUninit::uninit());
        unsafe { (*_STORE.get()).write(v); }

        unsafe { (*_STORE.get()).assume_init_mut() }
    }};
}

pub use leak_to_static;

fn aaaaaaa() {
    let a = 1;
    let b: &'static mut u32 = leak_to_static!(u32, a);

    static AAA: UnsafeSync<MaybeUninit<u32>> = UnsafeSync::new(MaybeUninit::uninit());
    unsafe { *AAA.get() }.write(a);
}