use crate::{arch::current::sync::IrqGuard, utils::sync::{LockGuard, SpinLock, SpinOnceLock}};
pub trait StdoutDevice: Sync {
    fn write_str(&self, s: &str) -> core::fmt::Result;
}

/// Make sure IntGuard is dropped *after* dropping the lock!
/// This is done by placing it the last
pub struct StdoutLock<'a> {
    inner: &'a dyn StdoutDevice,
    _int: IrqGuard,
}

impl<'a> core::fmt::Debug for StdoutLock<'a> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("StdoutLock")
            .field("inner", &"&dyn StdoutDevice")
            .field("_int", &self._int)
            .finish()
    }
}

impl core::fmt::Write for StdoutLock<'_> {
    fn write_str(&mut self, s: &str) -> core::fmt::Result {
        self.inner.write_str(s)
    }
}

static STDOUT: SpinLock<Option<&dyn StdoutDevice>> = SpinLock::new(None);

/// Can be called only once
pub fn set_stdout(tty: &'static dyn StdoutDevice) {
    STDOUT.lock().replace(tty);
    // STDOUT.set(SpinLock::new(tty)).ok().expect("STDOUT double initialization");
}

pub fn stdout() -> StdoutLock<'static> {
    StdoutLock {
        inner: STDOUT.lock().expect("Stdout is not initialized yet"),
        _int: IrqGuard::new(),
    }
}

