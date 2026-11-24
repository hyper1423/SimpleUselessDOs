use crate::{arch::x86_64::{addr_map, interrupts::{entry::fill_idt, idt::{Idt, IdtState}, pic::Pic8259}}, utils::mem::FixedBox};

#[derive(Debug)]
pub struct InitState {
    pub idt_state: IdtState,
    pub pic: Pic8259,
}

pub fn init_interrupts() -> InitState {
    let mut idt = Idt::new();
    fill_idt(&mut idt);

    let mut idt_state = IdtState::take().expect("IdtState must not have been taken");

    // SAFETY: IDT_ADDRESS does not overlap with other address ranges
    let idt = unsafe { FixedBox::new(addr_map::IDT_ADDRESS as *mut Idt, idt) };
    // SAFETY: we've just created this IDT
    unsafe { idt_state.replace_idt(idt); }

    let mut pic = Pic8259::take().expect("PIC8259 must not have been taken");
    // interrupts 0-31 are reserved, so let's shift them
    // SAFETY: 32 to 40 is unused
    unsafe { pic.remap(32, 40); }
    pic.set_mask(0); // unmask everything
    // pic.enable(); // enable
    
    InitState {
        idt_state,
        pic,
    }
}