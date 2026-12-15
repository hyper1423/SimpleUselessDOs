use core::{arch::{naked_asm}};

use crate::{arch::x86_64::interrupts::{exceptions, idt::{GateDesc, GateType, Idt}, pic::{self}}, interrupt, io::log, utils::{enum_tools::dupe, string::concatln}};

#[derive(Debug)]
#[repr(C)]
pub struct InterruptStackFrame {
    ip: usize,
    cs: usize,
    flags: usize,
    sp: usize,
    ss: usize,
}

/// This is for backtrace support.
/// Because x86-64 interrupt stack frame aligns RSP without telling us,
/// we can't use .cfi_adjust_cfa_offset! >:(
/// Instead we have to load CFA from memory, which is the `sp` field above.
/// And this introduces further complexity: LLVM-as doesn't support
/// arbitrary expressions for DWARF CFA... We have to use raw bytecode.
/// # Arguments
/// **The offset must be encoded in SLEB128 with exactly 2 bytes.**
/// # Reference
/// - DWARF5 specs: https://dwarfstd.org/doc/DWARF5.pdf
/// - x86-64 SysV64 specs: https://gitlab.com/x86-psABIs/x86-64-ABI/-/jobs/artifacts/master/raw/x86-64-ABI/abi.pdf?job=build
macro_rules! cfa_at {
    ([rsp + $ofs:literal]) => {
        /*
            def_cfa_expression(len_bytes=4) {   // DW_CFA_def_cfa_expression=0x0f 0x04
                res = rsp + $ofs                // DW_OP_breg7=0x77 $ofs
                res = *res                      // DW_OP_deref=0x06
            }
        */
        concat!(".cfi_escape 0x0f, 0x04, 0x77, ", $ofs, ", 0x06")
    };
}

/// See `cfa_at!`, this is near identical but assigns RIP instead.
macro_rules! rip_at {
    ([rsp + $ofs:literal]) => {
        /*
            expression(rip, len_bytes=3) {      // DW_CFA_expression=0x10 rip=0x10 0x03
                res = rsp + $ofs                // DW_OP_breg7=0x77 $ofs
            }
        */
        concat!(".cfi_escape 0x10, 0x10, 0x03, 0x77, ", $ofs)
    };
    ([rsp]) => { rip_at!([rsp + "0x80, 0x00"]) };
}

macro_rules! save_gpr {
    () => {concatln!(
        "mov [rsp+64], rax",
        "mov [rsp+56], rdi",
        "mov [rsp+48], rsi",
        "mov [rsp+40], rdx",
        "mov [rsp+32], rcx",
        "mov [rsp+24], r8",
        "mov [rsp+16], r9",
        "mov [rsp+8], r10",
        "mov [rsp], r11",
    )};
}
macro_rules! load_gpr {
    () => {concatln!(
        "mov rax, [rsp+64]",
        "mov rdi, [rsp+56]",
        "mov rsi, [rsp+48]",
        "mov rdx, [rsp+40]",
        "mov rcx, [rsp+32]",
        "mov r8, [rsp+24]",
        "mov r9, [rsp+16]",
        "mov r10, [rsp+8]",
        "mov r11, [rsp]",
    )};
}

#[unsafe(naked)]
extern "sysv64" fn isr<const I: usize>() {
    naked_asm!(
        ".cfi_startproc",
        ".cfi_signal_frame",
        cfa_at!([rsp + "0x80|24, 0x00"]),
        rip_at!([rsp]),

        "sub rsp, 72",
        cfa_at!([rsp + "0x80|96, 0x00"]),
        rip_at!([rsp + "0x80|72, 0x00"]),
        save_gpr!(), 

        "cld",               // sysv64 requirement (later restored by iretq)
        "mov rdi, {I}",      // vector idx
        "xor rsi, rsi",      // no error code
        "lea rdx, [rsp+72]", // stack frame
        "call {handler}",

        load_gpr!(),
        "add rsp, 72",
        cfa_at!([rsp + "0x80|24, 0x00"]),
        rip_at!([rsp]),

        "iretq",
        ".cfi_endproc",
        I = const I,
        handler = sym dispatch_interrupt,
    );
}


#[unsafe(naked)]
extern "sysv64" fn isr_err_code<const I: usize>() {
    // Same, except an error code (8 bytes) is pushed after RIP
    naked_asm!(
        ".cfi_startproc",
        ".cfi_signal_frame",
        cfa_at!([rsp + "0x80|32, 0x00"]),
        rip_at!([rsp + "0x80|8, 0x00"]),

        "sub rsp, 72",
        cfa_at!([rsp + "0x80|104, 0x00"]),
        rip_at!([rsp + "0x80|80, 0x00"]),
        save_gpr!(), 

        "cld",               // sysv64 requirement (later restored by iretq)
        "mov rdi, {}",       // vector idx
        "mov rsi, [rsp+72]", // error code
        "lea rdx, [rsp+80]", // stack frame
        "call {}",
        
        load_gpr!(),
        "add rsp, 80", // also pop the error code at the same time
        cfa_at!([rsp + "0x80|24, 0x00"]),
        rip_at!([rsp]),

        "iretq",
        ".cfi_endproc",
        const I,
        sym dispatch_interrupt,
    );
}


extern "sysv64" fn dispatch_interrupt(idx: usize, err_code: usize, isf: &InterruptStackFrame) {
    // In this state IF = 0 even if it was incoming IF 1
    // Such state must be resolved by either calling get_current_cpu().invalidate_if()
    // or by introducing an IntGuard

    match idx {
        ..0x20 => exceptions::dispatch(idx, err_code, isf),
        // 0x20..0x30 => pic::dispatch(idx, isf),
        // 0x30.. => unimplemented!("System interrupts are not yet supported (idx={idx})"),
        0x20.. => interrupt::handler::dispatch(idx),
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