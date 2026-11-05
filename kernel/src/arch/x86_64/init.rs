use crate::arch::x86_64::vga::{VgaTextMode, VgaTty};

pub struct ArchState {
    pub tty: VgaTty
}

pub fn arch_init() -> ArchState {
    let vga = VgaTextMode::take().expect("VGA already taken");
    ArchState {
        tty: VgaTty::new(vga)
    }
}