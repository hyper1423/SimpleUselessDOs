use crate::{drivers::pic::{IrqContext, PIC, Pic8259}, interrupt::{handler::{IntContext, set_handler}, sync::IrqGuard}, io::log, utils::sync::{LockGuard, SpinLock}};


pub type IrqHandler = fn(&IrqContext) -> ();
pub type IrqTable = [Option<IrqHandler>; 16];
static IRQ_TABLE: SpinLock<IrqTable> = SpinLock::new([None; 16]);

// pub fn lock_pic() -> LockGuard<'static, Pic8259> {
//     PIC.get().expect("PIC is not registered").lock()
// }

// pub fn set_irq_handler(idx: usize, f: Option<IrqHandler>) {
//     IRQ_TABLE.lock()[idx] = f;
// }

pub fn get_irq_table() -> LockGuard<'static, IrqTable> { IRQ_TABLE.lock() }


pub fn dispatch(ctx: &IntContext) {
    let _guard = IrqGuard::new();

    let idx = ctx.get_idx();
    let pic = PIC.lock();
    let mapped_idx = pic.get_mapped_idx(idx).unwrap();

    let f = IRQ_TABLE.lock()[mapped_idx];
    let context = IrqContext::new(pic, mapped_idx as u8);
    match f {
        Some(f) => {
            // We hold IrqContext out here to prevent f from dropping it on its own
            f(&context);
            drop(context);
        }
        None => {
            if context.is_spurious() {
                log::info!("Spurious IRQ{mapped_idx} received");
            } else {
                log::error!("IRQ{mapped_idx} handler (raw: {idx}) not present! Not sending EOI by default");
            }
        },
    }
}

pub fn attach_interrupts() {
    let (master, slave) = PIC.lock().current_mapping();
    for i in master..master+8 { set_handler(i as usize, dispatch); }
    for i in slave..slave+8 { set_handler(i as usize, dispatch); }
}