use core::{marker::PhantomData, mem::ManuallyDrop, ops::{Deref, DerefMut}, ptr::NonNull};

#[derive(Debug)]
pub struct FixedBox<T: ?Sized> {
    ptr: NonNull<T>,
    _data: PhantomData<T>,
}

impl<T> FixedBox<T> {
    pub unsafe fn new(ptr: *mut T, value: T) -> Self {
        let non_null = NonNull::new(ptr).expect("NullPointerException");

        // SAFETY: surely the ptr is aligned and not dangling, right caller?
        unsafe {
            non_null.write(value);
            Self::from_non_null(non_null)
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
    ($boxed:expr) => {{
        // https://doc.rust-lang.org/stable/reference/expressions.html#expression-attributes
        #[allow(unused_unsafe)]
        // SAFETY: extracted NonNull is immediately put into another box
        unsafe {
            // let rustc use NonNull coercion
            let ptr: NonNull<_> = FixedBox::into_non_null($boxed);
            FixedBox::from_non_null(ptr)
        }
    }};
}

pub(crate) use unsize;