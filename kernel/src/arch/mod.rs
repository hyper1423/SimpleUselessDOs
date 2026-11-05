pub mod x86_64;

#[cfg(target_arch = "x86_64")]
pub mod default {
    pub use crate::arch::x86_64::vga::TTY_UNLOCKED;
    pub use crate::arch::x86_64::init::arch_init;
}