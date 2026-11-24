// use crate::arch::x86_64::gdt::CodeDesc;

use core::arch::asm;
use core::mem::{ManuallyDrop, MaybeUninit};
use core::ptr::NonNull;

use crate::arch::default::Tty;
use crate::arch::x86_64::gdt::{Desc, Gdt, GdtContext, GdtState, GdtUnsized, SegContext};
use crate::arch::x86_64::interrupts::idt::IdtState;
use crate::arch::x86_64::interrupts::init::init_interrupts;
use crate::arch::x86_64::interrupts::pic::Pic8259;
use crate::arch::x86_64::{addr_map, interrupts, ps2};
use crate::arch::x86_64::vga::{VgaTextMode, VgaTty};
use crate::io::log;
use crate::utils::mem::{FixedBox, unsize};

#[derive(Debug)]
pub struct ArchState {
    pub gdt_state: GdtState,
    pub idt_state: IdtState,
    pub pic: Pic8259,
}

pub fn stdout_device() -> VgaTty {
    let vga = VgaTextMode::take().expect("VGA already taken");
    VgaTty::new(vga)
}

pub fn arch_init() -> ArchState {
    let int_init = init_interrupts();

    ArchState {
        gdt_state: GdtState::take().expect("Segment Register already taken"),
        idt_state: int_init.idt_state,
        pic: int_init.pic,
    }
}

pub fn test(state: &mut ArchState) {
    let mut asdf = 1234;
    log::error!("{asdf} asdf");
    unsafe { asdf += *(0x11111110002000 as *const i32); }
    unsafe {
        // asm!("int 0xD");
        // asm!("int 0xD");
        // asm!("int 0xD");
        // asm!("int 67");
        // asm!("xor ecx, ecx");
        // asm!("div rcx");
        // let num = *(0x1_2312_3123 as *const i32);
        // asm!("mov rax, [0x01]", out("rax") _);
    }
    
    log::error!("{asdf} asdf");

    // let mut gdtr = seg_reg.get_gdtr_mut();
    // let gdt: Gdt<5> = {
    //     let mut gdt = Gdt::<5>::new();
    //     // gdt.set(1, super::gdt::Desc::Code(CodeDesc(0)));
    //     let gdtp = state.get_gdtr().get();
    //     // writeln!(VgaTty::new(vga), "{} desc: {:#x}", seg_reg.get_cs_idx(), match gdtp.get(seg_reg.get_cs_idx()) { Desc::Code(x) => x.0, _ => todo!() }).unwrap();
    //     gdt.set(0, Desc::Null);
    //     gdt.set(1, gdtp.get(state.read_cs() as usize/8));
    //     gdt.set(2, gdtp.get(state.read_ds() as usize/8));
    //     // gdt.set(seg_reg.get_ds_idx(), gdtp.get(0));
    //     gdt
    // };
    
    // let mut space = MaybeUninit::uninit();

    // let boxed = unsafe {
    //     FixedBox::new(space.as_mut_ptr(), gdt)
    // };
    // // assert!(&raw const *boxed as *const () as u64 == 0xffff_ffff_8010_0000);
    // // unsafe { space.assume_init_drop() }
    
    // // let old = unsafe { state.replace_context(GdtContext {
    // //     gdt: unsize!(boxed),
    // //     seg_reg: SegContext { cs: 8, ds: 16, es: 16, fs: 16, gs: 16, ss: 16 }
    // // }) };

    // ps2::test();
    // idt::testie();

    // // super::asm::dump_and_halt(0,0,0,0);
    // // todo!();
    // // drop(gdtr);
    // // let oldu = unsize!(old);
    // // unsafe { state.write_ds(state.read_ds()); }
    // // unsafe { state.write_cs(state.read_cs()); }
    // unsafe {
    //     // let _prv = state.replace_context(old);
    //     // assert!(&raw const *gdt as *const () == gdt_ptr as *const ());
    //     // core::ptr::drop_in_place(&raw mut gdt);
    // };
}