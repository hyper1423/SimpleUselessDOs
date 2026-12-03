#[derive(Debug)]
#[repr(C, packed)]
pub struct VgaEntry {
    character: u8,
    color: u8,
}

impl VgaEntry {
    pub const fn new(character: u8, color: u8) -> Self {
        VgaEntry { character, color }
    }
}