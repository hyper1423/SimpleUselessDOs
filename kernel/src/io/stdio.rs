use crate::{arch::default::Tty, utils::sync::{LockGuard, SpinLazyLock, SpinLock, SpinOnceLock}};

static STDOUT: SpinOnceLock<SpinLock<Tty>> = SpinOnceLock::new();

/// Can be called only once
pub fn set_stdout(tty: Tty) {
    STDOUT.set(SpinLock::new(tty)).expect("STDOUT double initialization");
}

pub fn stdout() -> LockGuard<'static, Tty> {
    STDOUT.get().expect("Stdout is not initialized yet").lock()
}