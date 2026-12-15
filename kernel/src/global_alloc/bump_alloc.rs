use core::{alloc::GlobalAlloc, cell::UnsafeCell, fmt::Write as _, mem::MaybeUninit, sync::atomic::{AtomicPtr, Ordering::Relaxed}};

use crate::io::log;

/// very temporary :D

pub struct BumpAlloc<const N: usize> {
    begin: *mut u8,
    cursor: AtomicPtr<u8>,
}

impl<const N: usize> BumpAlloc<N> {
    pub const unsafe fn new_at(addr: *mut [u8; N]) -> Self {
        Self {
            begin: addr as *mut u8,
            cursor: AtomicPtr::new(addr as *mut u8),
        }
    }
}

unsafe impl<const N: usize> GlobalAlloc for BumpAlloc<N> {
    unsafe fn alloc(&self, layout: core::alloc::Layout) -> *mut u8 {
        loop {
            let prv = self.cursor.load(Relaxed);
            let aligned = prv.wrapping_add(prv.align_offset(layout.align()));
            let nxt = aligned.wrapping_add(layout.pad_to_align().size());
            if nxt > self.begin.wrapping_add(N) { return core::ptr::null_mut(); }
            match self.cursor.compare_exchange(prv, nxt, Relaxed, Relaxed) {
                Ok(_) => {
                    // log::warn!("Returning address {aligned:#?}");
                    // unsafe { writeln!(*crate::machine::current::stdout_unlocked(), "Returning addr {aligned:#?}").unwrap(); }
                    break aligned;
                },
                Err(_) => continue,
            }
        }
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: core::alloc::Layout) {
        // nah
    }
}

unsafe impl<const N: usize> Sync for BumpAlloc<N> {}