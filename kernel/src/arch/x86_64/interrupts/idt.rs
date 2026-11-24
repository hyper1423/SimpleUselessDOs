use core::{arch::{asm, naked_asm}, marker::PhantomData, ptr::{NonNull, slice_from_raw_parts_mut}};

use crate::{arch::x86_64::{asm::{IdtInfo, lidt, sidt}, interrupts}, io::log, utils::{enum_tools::dupe, mem::FixedBox, sync::take_once}};

#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct GateDesc {
    offset1: u16,
    selector: u16,
    ist: u8,
    type_dpl_p: u8,
    offset2: u16,
    offset3: u32,
    _resv: u32
}

#[repr(u8)]
#[derive(Debug)]
pub enum GateType {
    Interrupt = 0b1110,
    Trap = 0b1111,
}

impl GateDesc {
    pub fn new(
        offset: extern "sysv64" fn() -> (),
        selector: u16,
        ist: u8,
        gate_type: GateType,
        dpl: u8,
    ) -> Self {
        assert!(ist <= 0b111, "IST out of range");
        assert!(dpl <= 0b11, "DPL out of range");

        Self {
            offset1: offset as u16,
            selector: selector,
            ist: ist,
            // Bitfield structure:
            //  1 | dpl | dpl | unused | type | type | type | type
            // 1 for present
            type_dpl_p: (1 << 7) | (dpl << 5) | (gate_type as u8),
            offset2: (offset as usize >> 16) as u16,
            offset3: (offset as usize >> 32) as u32,
            _resv: 0,
        }
    }

    pub const fn zeroed() -> Self { Self {
        offset1: 0,
        selector: 0,
        ist: 0,
        type_dpl_p: 0,
        offset2: 0,
        offset3: 0,
        _resv: 0,
    } }
}


const IDT_SIZE: usize = 256;

#[derive(Debug)]
#[repr(transparent)]
pub struct Idt {
    data: [GateDesc; IDT_SIZE]
}

impl Idt {
    pub const fn new() -> Self {
        Self { data: [GateDesc::zeroed(); IDT_SIZE] }
    }

    pub const fn from_idtr(idtr: IdtInfo) -> *mut Self {
        assert!(idtr.address != 0, "Loaded nullptr");
        assert!(idtr.address.is_multiple_of(8), "IDT is not aligned to u64");
        assert!(idtr.limit == IDT_SIZE as u16*8, "IDT is smaller than 256");

        let table = slice_from_raw_parts_mut(idtr.address as *mut u64, idtr.limit as usize);
        table as *mut Self
    }
    
    pub const fn get(&self, idx: usize) -> GateDesc { self.data[idx] }

    pub const fn set(&mut self, idx: usize, desc: GateDesc) { self.data[idx] = desc; }
}

#[derive(Debug)]
pub struct IdtState {
    pub idtr: Idtr
}

take_once!(IdtState {
    idtr: Idtr::take().expect("Idtr must not had been taken"),
});

impl IdtState {
    pub fn get_idt(&self) -> Option<&Idt> { self.idtr.get() }
    pub fn get_idt_mut(&mut self) -> Option<&mut Idt> { self.idtr.get_mut() }

    pub fn get_idtr(&self) -> &Idtr { &self.idtr }
    pub fn get_idtr_mut(&mut self) -> &mut Idtr { &mut self.idtr }

    pub unsafe fn replace_idt(&mut self, idt: FixedBox<Idt>) -> Option<FixedBox<Idt>> {
        // SAFETY: given Idt is valid
        unsafe { self.idtr.replace(idt) }
    }
}

#[derive(Debug)]
pub struct Idtr {
    _data: PhantomData<Option<NonNull<Idt>>>,
}

take_once!(Idtr { _data: PhantomData });

impl Idtr {
    #[must_use = "Don't let it dangle"]
    pub unsafe fn replace(&mut self, idt: FixedBox<Idt>) -> Option<FixedBox<Idt>> {
        let sz = 256*8;
        let ptr = FixedBox::into_raw(idt);

        // SAFETY: idt is a valid IDT, and Idtr has been holding a valid IDT
        unsafe {
            let old = self.get_inner_ptr_mut();
            lidt(IdtInfo { limit: sz as u16, address: ptr as *const () as u64 });
            Some(FixedBox::from_raw(old?))
        }
    }

    pub fn get_inner_ptr(&self) -> Option<*const Idt> {
        let idt_info = sidt();
        if idt_info.address != 0 { Some(Idt::from_idtr(idt_info)) } else { None }
    }
    pub fn get_inner_ptr_mut(&mut self) -> Option<*mut Idt> {
        let idt_info = sidt();
        if idt_info.address != 0 { Some(Idt::from_idtr(idt_info)) } else { None }
    }

    pub fn get(&self) -> Option<&Idt> {
        // SAFETY: IDTR always points to a valid IDT
        unsafe { Some(&*self.get_inner_ptr()?) }
    }

    pub fn get_mut(&mut self) -> Option<&mut Idt> {
        // SAFETY: IDTR always points to a valid IDT
        unsafe { Some(&mut *self.get_inner_ptr_mut()?) }
    }
}

pub fn testie() {
    let mut idt = Idt::new();
    // idt.set(0x67, GateDesc::new(
    //     isr_int67,
    //     0x10,
    //     0,
    //     GateType::Interrupt,
    //     0,
    // ));
    interrupts::entry::fill_idt(&mut idt);

    let mut state = IdtState::take().unwrap();
    unsafe {
        let _ = state.idtr.replace(FixedBox::new(0xffff_ffff_8020_0000 as *mut Idt, idt));
        asm!("int 0x67");
    }
}