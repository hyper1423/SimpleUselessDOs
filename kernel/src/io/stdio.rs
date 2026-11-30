use crate::{arch::default::{IntGuard, Tty}, utils::sync::{LockGuard, SpinLazyLock, SpinLock, SpinOnceLock}};

/// Make sure IntGuard is dropped *after* dropping the lock!
/// This is done by placing it the last
#[derive(Debug)]
pub struct StdoutLock<'a> {
    inner: LockGuard<'a, Tty>,
    _int: IntGuard,
}

impl core::fmt::Write for StdoutLock<'_> {
    fn write_str(&mut self, s: &str) -> core::fmt::Result {
        self.inner.write_str(s)
    }
}

static STDOUT: SpinOnceLock<SpinLock<Tty>> = SpinOnceLock::new();

/// Can be called only once
pub fn set_stdout(tty: Tty) {
    STDOUT.set(SpinLock::new(tty)).expect("STDOUT double initialization");
}

pub fn stdout() -> StdoutLock<'static> {
    StdoutLock {
        inner: STDOUT.get().expect("Stdout is not initialized yet").lock(),
        _int: IntGuard::new(),
    }
}