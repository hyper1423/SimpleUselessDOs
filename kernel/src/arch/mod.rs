pub mod x86_64;

#[cfg(target_arch = "x86_64")]
pub mod default {
    pub use crate::arch::x86_64::vga::TTY_UNLOCKED;
    pub use crate::arch::x86_64::init::stdout_device;
    pub use crate::arch::x86_64::init::arch_init;
    pub use crate::arch::x86_64::init::test;
    pub use crate::arch::x86_64::interrupts;

    pub type Tty = crate::arch::x86_64::vga::VgaTty;
    pub use crate::arch::x86_64::interrupts::sync::IntGuard;
}