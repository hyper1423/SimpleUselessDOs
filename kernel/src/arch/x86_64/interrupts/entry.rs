use core::{arch::{naked_asm}};

use crate::{arch::x86_64::interrupts::{idt::{GateDesc, GateType, Idt}, pic::Pic8259}, io::log, utils::{enum_tools::dupe, sync::{SpinLock, SpinOnceLock}}};

#[derive(Debug)]
#[repr(C)]
pub struct InterruptStackFrame {
    ip: usize,
    cs: usize,
    flags: usize,
    sp: usize,
    ss: usize,
}

#[unsafe(naked)]
extern "sysv64" fn isr<const I: usize>() {
    naked_asm!(
        "push rax",
        "push rdi",
        "push rsi",
        "push rdx",
        "push rcx",
        "push r8",
        "push r9",
        "push r10",
        "push r11",
        "cld",
        "mov rdi, {}",
        "xor rsi, rsi",
        "lea rdx, [rsp+72]", // stack frame
        "call {}",
        "pop r11",
        "pop r10",
        "pop r9",
        "pop r8",
        "pop rcx",
        "pop rdx",
        "pop rsi",
        "pop rdi",
        "pop rax",
        "iretq",
        const I,
        sym dispatch_interrupt,
    );
}


#[unsafe(naked)]
extern "sysv64" fn isr_err_code<const I: usize>() {
    naked_asm!(
        "push rax",
        "push rdi",
        "push rsi",
        "push rdx",
        "push rcx",
        "push r8",
        "push r9",
        "push r10",
        "push r11",
        "cld",
        "mov rdi, {}",
        "mov rsi, [rsp+72]", // error code
        "lea rdx, [rsp+80]", // stack frame
        "call {}",
        "pop r11",
        "pop r10",
        "pop r9",
        "pop r8",
        "pop rcx",
        "pop rdx",
        "pop rsi",
        "pop rdi",
        "pop rax",
        "add rsp, 8", // error code
        "iretq",
        const I,
        sym dispatch_interrupt,
    );
}


extern "sysv64" fn dispatch_interrupt(idx: usize, err_code: usize, isf: &InterruptStackFrame) {
    match idx {
        0x0 => panic!("Divi:SION by zero"),
        0x6 => panic!("Invalid opcode"),
        0x8 => panic!("Double Fault!!!"),
        0xD => panic!("General Protection Fault\nerr_code = {err_code}\n{isf:#x?}"),
        0xE => panic!("Page Fault\nerr_code = {err_code}\n{isf:#x?}"),

        0x20..0x30 => super::ps2::handle_ps2(),
        _ => log::error!("Unsupported interrupt {idx:#x} (dec {idx})"),
    }
}



pub fn fill_idt(idt: &mut Idt) {
    dupe!(const _I0: usize; [0, 1, 2, 3]*64; {
        dupe!(const _I1: usize; _I0 + [0, 1, 2, 3]*16; {
            dupe!(const _I2: usize; _I1 + [0, 1, 2, 3]*4; {
                dupe!(const I: usize; _I2 + [0, 1, 2, 3]; {
                    idt.set(I, GateDesc::new(
                        isr::<I>,
                        0x10, // This is GDT .code64 (may change later)
                        0,
                        // Trap for exceptions, interrupt otherwise
                        if I < 0x20 { GateType::Trap } else { GateType::Interrupt },
                        0,
                    ));
                });
            });
        });
    });

    // All exceptions with error codes
    dupe!(const I: usize; [0x8, 0xA, 0xB, 0xC, 0xD, 0xE, 0x11, 0x15, 0x1D, 0x1E]; {
        idt.set(I, GateDesc::new(
            isr_err_code::<I>,
            0x10, // This is GDT .code64 (may change later)
            0,
            GateType::Trap,
            0,
        ));
    });
}