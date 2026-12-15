// use crate::{arch::x86_64::interrupts::{entry::InterruptStackFrame, pic::{IrqContext, IrqTable}}, drivers::ps2::{get_ps2_controller, ScanCode}, io::log};

// pub fn register_irq(table: &mut IrqTable) {
//     table[0] = Some(|_, _| {});
//     table[1] = Some(handle_ps2_keyboard);
// }

// pub fn handle_ps2_keyboard(_ctx: &IrqContext, _isf: &InterruptStackFrame) {
//     let ps2 = get_ps2_controller();
//     let res = ps2.poll_data();
//     if let Some(key) = ScanCode::try_from(res as usize).ok().and_then(|x| x.to_ascii()) {
//         log::info!("Keyboard! '{}'", key as char);
//     }
// }