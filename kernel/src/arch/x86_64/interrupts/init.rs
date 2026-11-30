use core::mem::MaybeUninit;

use crate::{arch::{default::IntGuard, x86_64::{addr_map, cpu::get_current_cpu, interrupts::{entry::fill_idt, idt::Idt, pic, ps2}}}, utils::mem::{ArcInner, FixedArc}};

#[derive(Debug)]
pub struct InitState {
    // pub idt_state: IdtState,
    // pub pic: pic::Pic8259,
}

pub fn init_interrupts() -> InitState {
    let mut idt = Idt::new();
    fill_idt(&mut idt);
    
    // SAFETY: IDT_ADDRESS does not overlap with other address ranges
    // dump_and_halt(0, 0, 0, 0);
    let idt = unsafe { FixedArc::new(addr_map::IDT_ADDRESS as *mut MaybeUninit<ArcInner<Idt>>, idt) };
    // SAFETY: we've just created this IDT
    unsafe { get_current_cpu().idtr.set(idt); }
    
    let mut pic = pic::Pic8259::take().expect("PIC8259 must not have been taken");
    // interrupts 0-31 are reserved, so let's shift them
    
    // SAFETY: 32 to 40 is unused
    unsafe { pic.remap(32, 40); }
    
    pic.set_mask(0); // unmask everything
    pic::register_pic(pic);
    
    // enable keyboard handler
    ps2::register_irq(&mut pic::get_irq_table());
    
    // SAFETY: we've remapped PIC to not overlap with CPU exceptions
    unsafe { get_current_cpu().enable_interrupts(); }
    
    InitState {
    //     // idt_state,
    //     pic,
    }
}