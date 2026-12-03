pub mod io;

use crate::{arch, drivers::{self, vga::{VgaTextMode, VgaTty}}, utils::sync::{SpinLazyLock, SpinLock}};

static STDOUT_DEVICE: SpinLazyLock<SpinLock<VgaTty>> = SpinLazyLock::new(|| {
    drivers::vga::init();
    SpinLock::new(VgaTty::new(VgaTextMode::take().expect("VGA stolen??")))
});

pub fn stdout_device() -> &'static SpinLock<VgaTty> {
    &STDOUT_DEVICE
}

pub fn stdout_unlocked() -> *mut VgaTty {
    drivers::vga::TTY_UNLOCKED.get()
}

pub fn init() -> arch::current::ArchState {
    let state = arch::current::init();
    drivers::ps2::init();
    state
}

pub fn test() {
    arch::current::test();
}