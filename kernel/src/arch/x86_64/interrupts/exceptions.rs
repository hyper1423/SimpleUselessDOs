use crate::arch::x86_64::{cpu::get_current_cpu, interrupts::entry::InterruptStackFrame};

pub fn dispatch(idx: usize, err_code: usize, isf: &InterruptStackFrame) {
    unsafe { get_current_cpu().invalidate_if(); }
    match idx {
        0x0 => zero_div(),
        0x6 => invalid_opcode(),
        0x8 => double_fault(),
        0xD => gp_fault(err_code, isf),
        0xE => page_fault(err_code, isf),
        _ => panic!("Unknown exception vector {idx} with err_code {err_code}"),
    }
}

pub fn zero_div() {
    panic!("Divi:SION by zero");
}
pub fn invalid_opcode() {
    panic!("Invalid Opcode\nOp Op Op Op Oppan Gangnam Style");
}
pub fn double_fault() {
    panic!("Double Fault!!!");
}
pub fn gp_fault(err_code: usize, isf: &InterruptStackFrame) {
    panic!("General Protection Fault\nerr_code = {err_code}\n{isf:#x?}");
}
pub fn page_fault(err_code: usize, isf: &InterruptStackFrame) {
    panic!("Page Fault\nerr_code = {err_code}\n{isf:#x?}");
}

