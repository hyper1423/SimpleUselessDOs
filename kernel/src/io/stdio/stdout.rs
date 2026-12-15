extern crate alloc;
use alloc::boxed::Box;

use core::fmt::Write;

use crate::{interrupt::sync::{IrqGuard, IrqLockGuard, IrqSpinLock}, io, utils::sync::{LockGuard, SpinLock, SpinOnceLock}};

// #[derive(Debug)]
pub struct Stdout {
    inner: IrqGuard<LockGuard<'static, Box<dyn io::Write + Send>>>,
}

impl Write for Stdout {
    fn write_str(&mut self, s: &str) -> core::fmt::Result {
        let Ok(len) = self.inner.write(s.as_bytes()) else { return Err(core::fmt::Error); };
        if len == s.len() { Ok(()) } else { Err(core::fmt::Error) }
    }
}

static STDOUT: SpinOnceLock<SpinLock<Box<dyn io::Write + Send>>> = SpinOnceLock::new();

/// Can be called only once
pub fn set_stdout(tty: Box<dyn io::Write + Send>) {
    // STDOUT.set(SpinLock::new(tty));
    STDOUT.set(SpinLock::new(tty)).ok().expect("STDOUT double initialization");
}

pub fn stdout() -> Stdout {
    Stdout {
        inner: IrqGuard::new_with(|| STDOUT.get().expect("Stdout is not initialized yet").lock())
    }
}

