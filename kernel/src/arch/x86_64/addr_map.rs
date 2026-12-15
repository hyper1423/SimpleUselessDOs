pub const STACK_TOP: *const () = 0xffff_ffff_8020_0000 as *const ();
pub const IDT_ADDRESS: *const () = 0xffff_ffff_8030_0000 as *const ();
pub const HEAP: *mut [u8; 0x1000_0000] = 0xffff_ffff_8400_0000 as *mut [u8; _];
