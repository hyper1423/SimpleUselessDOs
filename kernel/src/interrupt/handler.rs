use crate::{interrupt::sync::IrqGuard, io::log, utils::sync::{LockGuard, SpinLock}};

pub type IntHandler = fn(&IntContext);
pub struct IntContext {
    idx: usize,
}
impl IntContext {
    pub fn get_idx(&self) -> usize { self.idx }
}

static TABLE: [SpinLock<Option<IntHandler>>; 256] = [const { SpinLock::new(None) }; 256];

pub fn get_handler(idx: usize) -> Option<IntHandler> {
    *TABLE[idx].lock()
}
pub fn set_handler(idx: usize, f: IntHandler) -> Option<IntHandler> {
    let res = TABLE[idx].lock().replace(f);
    assert!(res.is_none(), "DEBUG; Attempted to overwrite handler at idx {idx}");
    res
}

pub fn dispatch(idx: usize) {
    // let _guard = IrqGuard::new();
    let ctx = IntContext { idx };
    match get_handler(idx) {
        Some(f) => f(&ctx),
        None => log::error!("Interrupt {idx} not present!")
    }
}