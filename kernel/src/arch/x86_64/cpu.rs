use core::mem::replace;

use crate::{arch::x86_64::{asm::*, gdt::GdtUnsized, interrupts::idt::Idt}, interrupt::sync::IrqLockGuard, io::log, utils::{mem::{FixedArc, MaybeOwned}, sync::{LockGuard, SpinLazyLock, SpinLock, }}};

/// Everything a CPU needs to know
#[derive(Debug)]
pub struct CpuCore {
    pub id: usize,
    pub gdtr: Gdtr,
    pub idtr: Idtr,

    // IMPORTANT
    // These can be safely !Sync bc only the current CPU accesses these
    pub irq_guard_cnt: usize,
    pub irq_enabled: bool,
}

impl CpuCore {
    /// Sets irq_enabled = 1.
    /// 
    /// Canonical IF = (irq_enabled) && (irq_guard_cnt == 0),
    /// but IF may differ from canonical IF if it was set externally by CPU's interrupt servicing
    /// 
    /// # Safety
    /// IrqGuard must be present when calling this function. Make sure the PIC is configured correctly before calling.
    pub unsafe fn enable_irq(&mut self) {
        self.irq_enabled = true;
        if self.irq_guard_cnt == 0 {
            panic!("called without IrqGuard!");
            // unsafe { sti(); }
        }
    }

    /// Sets irq_enabled = 0.
    pub fn disable_irq(&mut self) {
        // swap orders so that interrupt cannot fire when irq_enabled == false
        // I don't know if it matters though
        if self.irq_guard_cnt == 0 { cli(); }
        self.irq_enabled = false;
    }

    /// Force updates IF to canonical IF, useful when it was set externally by e.g. interrupts.
    pub unsafe fn invalidate_if(&mut self) {
        if self.irq_guard_cnt == 0 && self.irq_enabled {
            panic!("called without IrqGuard!");
            // unsafe { sti(); }
        }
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
        irq_guard_cnt: 0,
        irq_enabled: false,
    })
});

/// TODO: Implement a preemption guard s.t. the current cpu doesn't change
pub fn current_cpu() -> IrqLockGuard<'static, CpuCore> {
    // if X != 5 && X != 6 { log::error!("X: {X}"); }
    IrqLockGuard::lock_and_upgrade(&CPU0)
}

/// preemption guard also needed
pub fn current_cpu_irq_unlocked() -> LockGuard<'static, CpuCore> {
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