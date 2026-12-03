mod x86_64;

#[cfg(target_arch = "x86_64")]
pub mod current {
    pub use crate::arch::x86_64::*;
    // pub use crate::arch::x86_64::vga::TTY_UNLOCKED;
    // pub use crate::arch::x86_64::init;
    // pub use crate::arch::x86_64::interrupts;
    // pub use crate::arch::x86_64::io;

    // // pub type Tty = crate::arch::x86_64::vga::VgaTty;
    // pub use crate::arch::x86_64::interrupts::sync::IntGuard;
}