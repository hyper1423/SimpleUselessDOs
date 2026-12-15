// use crate::{arch::x86_64::{cpu::current_cpu, interrupts::entry::InterruptStackFrame}, drivers::pic::{IrqContext, Pic8259}, interrupt::sync::IrqGuard, io::log, machine::current::io::pic::*, utils::sync::{LockGuard, SpinLock, SpinOnceLock, take_once}};

// pub type IrqHandler = fn(&IrqContext, &InterruptStackFrame) -> ();
// pub type IrqTable = [Option<IrqHandler>; 16];
// static PIC: SpinOnceLock<SpinLock<Pic8259>> = SpinOnceLock::new();
// static IRQ_TABLE: SpinLock<IrqTable> = SpinLock::new([None; 16]);

// pub fn register_pic(pic: Pic8259) {
//     PIC.set(SpinLock::new(pic)).expect("PIC is already set");
// }

// pub fn lock_pic() -> LockGuard<'static, Pic8259> {
//     PIC.get().expect("PIC is not registered").lock()
// }

// // pub fn set_irq_handler(idx: usize, f: Option<IrqHandler>) {
// //     IRQ_TABLE.lock()[idx] = f;
// // }

// pub fn get_irq_table() -> LockGuard<'static, IrqTable> { IRQ_TABLE.lock() }


// pub fn dispatch(idx: usize, isf: &InterruptStackFrame) {
//     let _guard = IrqGuard::new();
//     let pic = lock_pic();
//     let mapped_idx = pic.get_mapped_idx(idx);
//     let f = IRQ_TABLE.lock()[mapped_idx];
//     match f {
//         Some(f) => {
//             // We hold IrqContext out here to prevent f from dropping it on its own
//             let context = IrqContext {
//                 pic,
//                 irq: idx as u8,
//             };
//             f(&context, isf);
//             drop(context);
//         }
//         None => log::error!("IRQ{mapped_idx} handler (raw: {idx}) not present! Not sending EOI by default"),
//     }
// }