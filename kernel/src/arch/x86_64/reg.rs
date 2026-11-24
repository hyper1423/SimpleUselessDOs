use core::{marker::PhantomData, mem::swap, ops::{Deref, DerefMut}, ptr::NonNull};

use crate::{arch::x86_64::{asm::*, gdt::GdtUnsized}, utils::{mem::FixedBox, sync::take_once}};

#[derive(Debug)]
pub struct Gdtr {
    _data: PhantomData<NonNull<GdtUnsized>>,
}

take_once!(Gdtr { _data: PhantomData });

impl Gdtr {
    #[must_use = "Don't let it dangle"]
    pub unsafe fn replace(&mut self, gdt: FixedBox<GdtUnsized>) -> FixedBox<GdtUnsized> {
        let sz = gdt.len()*8;
        let ptr = FixedBox::into_raw(gdt);

        // SAFETY: gdt is a valid GDT, and Gdtr has been holding a valid GDT
        unsafe {
            let old = self.get_inner_ptr_mut();
            lgdt(GdtInfo { limit: sz as u16, address: ptr as *const () as u64 });
            FixedBox::from_raw(old)
        }
    }

    pub fn get_inner_ptr(&self) -> *const GdtUnsized { GdtUnsized::from_gdtr(sgdt()) }
    pub unsafe fn get_inner_ptr_mut(&mut self) -> *mut GdtUnsized { GdtUnsized::from_gdtr(sgdt()) }

    pub fn get(&self) -> &GdtUnsized {
        // SAFETY: GDTR always points to a valid GDT
        unsafe { &*self.get_inner_ptr() }
    }

    pub unsafe fn get_mut(&mut self) -> &mut GdtUnsized {
        // SAFETY: GDTR always points to a valid GDT
        unsafe { &mut *self.get_inner_ptr_mut() }
    }
}







