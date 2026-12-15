mod bump_alloc;

use bump_alloc::BumpAlloc;

use crate::arch;

#[global_allocator]
static _ALLOC: BumpAlloc<0x1000_0000> = unsafe { BumpAlloc::new_at(arch::current::addr_map::HEAP) };