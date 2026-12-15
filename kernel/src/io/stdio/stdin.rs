extern crate alloc;
use alloc::boxed::Box;

use crate::{interrupt::sync::IrqGuard, io, utils::sync::{LockGuard, SpinLock, SpinOnceLock}};

pub struct Stdin {
    inner: LockGuard<'static, Box<dyn io::BufRead + Send>>,
}

impl io::Read for Stdin {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        self.inner.read(buf)
    }
}

impl io::BufRead for Stdin {
    fn fill_buf(&mut self) -> io::Result<&[u8]> {
        self.inner.fill_buf()
    }

    fn consume(&mut self, amount: usize) {
        self.inner.consume(amount);
    }
}

static STDIN: SpinOnceLock<SpinLock<Box<dyn io::BufRead + Send>>> = SpinOnceLock::new();

/// Can be called only once
pub fn set_stdin(tty: Box<dyn io::BufRead + Send>) {
    // STDOUT.set(SpinLock::new(tty));
    STDIN.set(SpinLock::new(tty)).ok().expect("STDIN double initialization");
}

pub fn stdin() -> Stdin {
    Stdin {
        // inner: IrqGuard::new_with(|| STDIN.get().expect("Stdin is not initialized yet").lock())
        inner: STDIN.get().expect("Stdin is not initialized yet").lock()
    }
}
