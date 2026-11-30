use core::mem::replace;

use crate::{arch::x86_64::{asm::*, gdt::GdtUnsized, interrupts::idt::Idt}, io::log, utils::{mem::{FixedArc, MaybeOwned}, sync::{LockGuard, SpinLazyLock, SpinLock, }}};

/// Everything a CPU needs to know
#[derive(Debug)]
pub struct CpuCore {
    pub id: usize,
    pub gdtr: Gdtr,
    pub idtr: Idtr,

    // IMPORTANT
    // These can be safely !Sync bc only the current CPU accesses these
    pub int_guard_cnt: usize,
    pub int_enabled: bool,
}

impl CpuCore {
    /// Set int_enabled = 1
    /// 
    /// Canonical IF = (int_enabled) && (int_guard_cnt == 0),
    /// but IF may differ from canonical IF if it was set externally by CPU's interrupt servicing
    /// 
    /// # Safety
    /// Make sure the PIC is configured correctly before calling this
    pub unsafe fn enable_interrupts(&mut self) {
        self.int_enabled = true;
        if self.int_guard_cnt == 0 { unsafe { sti(); } }
    }

    /// Set int_enabled = 0
    pub fn disable_interrupts(&mut self) {
        // swap orders so that interrupt cannot fire when int_enabled == false
        // I don't know if it matters though
        if self.int_guard_cnt == 0 { cli(); }
        self.int_enabled = false;
    }

    /// Force update IF to canonical IF, useful when it was set externally by e.g. interrupts
    pub unsafe fn invalidate_if(&mut self) {
        if self.int_guard_cnt == 0 && self.int_enabled { unsafe { sti(); } }
        else { cli(); }
    }
}

static CPU0: SpinLazyLock<SpinLock<CpuCore>> = SpinLazyLock::new(|| {
    SpinLock::new(CpuCore {
        id: 0,
        gdtr: Gdtr {
            ptr: MaybeOwned::Borrowed(
                unsafe { GdtUnsized::from_gdtr(sgdt()).as_mut_unchecked() }
            )
        },
        idtr: Idtr {
            ptr: None
        },
        int_guard_cnt: 0,
        int_enabled: false,
    })
});

/// TODO: Implement a preemption guard s.t. the current cpu doesn't change
pub fn get_current_cpu() -> LockGuard<'static, CpuCore> {
    // if X != 5 && X != 6 { log::error!("X: {X}"); }
    CPU0.lock()
}

#[derive(Debug)]
pub struct Gdtr {
    ptr: MaybeOwned<'static, FixedArc<GdtUnsized>>
}

impl Gdtr {
    pub unsafe fn set(&mut self, gdt: FixedArc<GdtUnsized>) -> MaybeOwned<'_, FixedArc<GdtUnsized>> {
        let sz = gdt.len()*8;
        let ptr = FixedArc::as_ptr(&gdt);
        let old = replace(&mut self.ptr, MaybeOwned::Owned(gdt));

        // SAFETY: gdt is a valid GDT
        unsafe { lgdt(GdtInfo { limit: sz as u16, address: ptr as *const () as u64 }); }
        old
    }

    pub fn get(&self) -> &GdtUnsized { &self.ptr }
}



#[derive(Debug)]
pub struct Idtr {
    ptr: Option<FixedArc<Idt>>
}

impl Idtr {
    pub unsafe fn set(&mut self, idt: FixedArc<Idt>) -> Option<FixedArc<Idt>> {
        let sz = 256*8;
        let ptr = FixedArc::as_ptr(&idt);
        let old = replace(&mut self.ptr, Some(idt));

        // SAFETY: idt is a valid IDT
        unsafe { lidt(IdtInfo { limit: sz as u16, address: ptr as *const () as u64 }); }
        old
    }

    pub fn get(&self) -> Option<&Idt> { self.ptr.as_deref() }

    // #[must_use = "Don't let it dangle"]
    // pub unsafe fn replace(&mut self, idt: FixedBox<Idt>) -> Option<FixedBox<Idt>> {
    //     let sz = 256*8;
    //     let ptr = FixedBox::into_raw(idt);

    //     // SAFETY: idt is a valid IDT, and Idtr has been holding a valid IDT
    //     unsafe {
    //         let old = self.get_inner_ptr_mut();
    //         lidt(IdtInfo { limit: sz as u16, address: ptr as *const () as u64 });
    //         Some(FixedBox::from_raw(old?))
    //     }
    // }

    // pub fn get_inner_ptr(&self) -> Option<*const Idt> {
    //     let idt_info = sidt();
    //     if idt_info.address != 0 { Some(Idt::from_idtr(idt_info)) } else { None }
    // }
    // pub fn get_inner_ptr_mut(&mut self) -> Option<*mut Idt> {
    //     let idt_info = sidt();
    //     if idt_info.address != 0 { Some(Idt::from_idtr(idt_info)) } else { None }
    // }

    // pub fn get(&self) -> Option<&Idt> {
    //     // SAFETY: IDTR always points to a valid IDT
    //     unsafe { Some(&*self.get_inner_ptr()?) }
    // }

    // pub fn get_mut(&mut self) -> Option<&mut Idt> {
    //     // SAFETY: IDTR always points to a valid IDT
    //     unsafe { Some(&mut *self.get_inner_ptr_mut()?) }
    // }
}