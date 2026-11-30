#[derive(Debug)]
pub struct CodeDesc(pub u64);
#[derive(Debug)]
pub struct DataDesc(pub u64);
#[derive(Debug)]
pub struct SysSegDesc(pub u64, pub u64);

#[derive(Debug)]
pub enum Desc {
    Null,
    Code(CodeDesc),
    Data(DataDesc),
    SysSeg(SysSegDesc),
}

/// Present bit
const DESC_BIT_P: u64 = 1 << 47;
/// Descriptor Type bit
const DESC_BIT_S: u64 = 1 << 44;
/// Executable bit
const DESC_BIT_E: u64 = 1 << 43; 


// use core::slice::slice_from_raw_parts_mut;

use core::ops::{Deref, DerefMut};
use core::ptr::{slice_from_raw_parts, slice_from_raw_parts_mut};

use crate::utils::mem::FixedBox;
use crate::arch::x86_64::asm::*;

#[derive(Debug)]
#[repr(transparent)]
pub struct Gdt<const N: usize> {
    data: [u64; N]
}

#[derive(Debug)]
#[repr(transparent)]
pub struct GdtUnsized {
    data: [u64]
}


impl<const N: usize> Gdt<N> {
    pub const fn new() -> Self {
        assert!(N*8 <= u16::MAX as usize, "N*8 is outside 16-bit range");
        Self { data: [0; N] }
    }
}

impl<const N: usize> Deref for Gdt<N> {
    type Target = GdtUnsized;

    fn deref(&self) -> &Self::Target {
        // SAFETY: the repr of Gdt<[u64]> is transparent, i.e. same to [u64]
        unsafe { &*(slice_from_raw_parts(self.data.as_ptr(), N) as *const Self::Target) }
    }
}
impl<const N: usize> DerefMut for Gdt<N> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        // SAFETY: same as deref immutable
        unsafe { &mut *(slice_from_raw_parts_mut(self.data.as_mut_ptr(), N) as *mut Self::Target) }
    }
}

impl GdtUnsized {
    pub const fn from_gdtr(gdtr: GdtInfo) -> *mut Self {
        assert!(gdtr.address != 0, "Bro don't try to load nullptr");
        assert!(gdtr.address.is_multiple_of(8), "GDT is not aligned to u64");

        let table = slice_from_raw_parts_mut(gdtr.address as *mut u64, gdtr.limit as usize);
        table as *mut Self
    }
    
    pub const fn get(&self, idx: usize) -> Desc {
        let entry = self.data[idx];

        if entry == 0 { return Desc::Null; }
        if entry & DESC_BIT_P == 0 {
            // panic!("table[{idx}] present bit not set: {entry:#x}");
            panic!("Present bit not set");
        }
        if entry & DESC_BIT_S == 0 { return Desc::SysSeg(SysSegDesc(entry, self.data[idx+1])); }
        if entry & DESC_BIT_E == 0 { return Desc::Data(DataDesc(entry)); }
        else { return Desc::Code(CodeDesc(entry)); }
    }

    pub const fn set(&mut self, idx: usize, desc: Desc) {
        match desc {
            Desc::Null => { self.data[idx] = 0; },
            Desc::Code(code) => { self.data[idx] = code.0; },
            Desc::Data(data) => { self.data[idx] = data.0; },
            Desc::SysSeg(sys_seg) => {
                self.data[idx] = sys_seg.0;
                self.data[idx+1] = sys_seg.1;
            },
        }
    }

    pub const fn len(&self) -> usize { self.data.len() }
}

#[derive(Debug)]
pub struct SegContext {
    pub cs: u16,
    pub ds: u16,
    pub es: u16,
    pub fs: u16,
    pub gs: u16,
    pub ss: u16,
}

#[derive(Debug)]
pub struct GdtContext {
    pub gdt: FixedBox<GdtUnsized>,
    pub seg_reg: SegContext,
}

// #[derive(Debug)]
// pub struct GdtState {
//     gdtr: Gdtr,
//     _seg_reg: PhantomData<[u16; 6]>,
// }

// take_once!(GdtState {
//     gdtr: Gdtr::take().expect("Gdtr must not be taken"),
//     _seg_reg: PhantomData
// });

// impl GdtState {
//     /// If you need to modify GDT, use replace_context or get_gdtr_mut
//     pub fn get_gdt(&self) -> &GdtUnsized { self.get_gdtr().get() }

//     pub fn get_gdtr(&self) -> &Gdtr { &self.gdtr }

//     /// HYPER UNSAFE: modifying GDT may cause #GP
//     pub unsafe fn get_gdtr_mut(&mut self) -> &mut Gdtr { &mut self.gdtr }

//     /// HYPER UNSAFE: modifying GDT may cause #GP
//     /// Assign new GDT and invalidate selector caches
//     /// Make sure the GDT context is valid
//     pub unsafe fn replace_context(&mut self, ctx: GdtContext) -> GdtContext {
//         // SAFETY: given GDT is valid, and we're going to replace segment registers real quick
//         let prv_gdt = unsafe { self.gdtr.replace(ctx.gdt) };
//         let ret = GdtContext {
//             gdt: prv_gdt,
//             seg_reg: self.read_seg()
//         };
//         // SAFETY: given segment registers are valid
//         unsafe { self.write_seg(ctx.seg_reg); }
//         ret
//     }

//     pub fn read_seg(&self) -> SegContext {
//         SegContext {
//             cs: self.read_cs(),
//             ds: self.read_ds(),
//             es: self.read_es(),
//             fs: self.read_fs(),
//             gs: self.read_gs(),
//             ss: self.read_ss(),
//         }
//     }
    
//     pub fn read_cs(&self) -> u16 { read_cs() }
//     pub fn read_ds(&self) -> u16 { read_ds() }
//     pub fn read_es(&self) -> u16 { read_es() }
//     pub fn read_fs(&self) -> u16 { read_fs() }
//     pub fn read_gs(&self) -> u16 { read_gs() }
//     pub fn read_ss(&self) -> u16 { read_ss() }

//     /// HYPER UNSAFE: may result in a triple fault
//     pub unsafe fn write_seg(&mut self, ctx: SegContext) {
//         // SAFETY: the context is assumed valid
//         unsafe {
//             self.write_cs(ctx.cs);
//             self.write_ds(ctx.ds);
//             self.write_es(ctx.es);
//             self.write_fs(ctx.fs);
//             self.write_gs(ctx.gs);
//             self.write_ss(ctx.ss);
//         }
//     }

//     /// HYPER UNSAFE: may result in a triple fault
//     pub unsafe fn write_cs(&mut self, offset: u16) {
//         unsafe {
//             self.validate_code(offset);
//             write_cs(offset as u16)
//         };
//     }
//     pub unsafe fn write_ds(&mut self, offset: u16) {
//         unsafe {
//             self.validate_data(offset);
//             write_ds(offset as u16)
//         };
//     }
//     pub unsafe fn write_es(&mut self, offset: u16) {
//         unsafe {
//             self.validate_data(offset);
//             write_es(offset as u16)
//         };
//     }
//     pub unsafe fn write_fs(&mut self, offset: u16) {
//         unsafe {
//             self.validate_data(offset);
//             write_fs(offset as u16)
//         };
//     }
//     pub unsafe fn write_gs(&mut self, desc_idx: u16) {
//         unsafe {
//             self.validate_data(desc_idx);
//             write_gs(desc_idx as u16)
//         };
//     }
//     pub unsafe fn write_ss(&mut self, offset: u16) {
//         unsafe {
//             self.validate_data(offset);
//             write_ss(offset as u16)
//         };
//     }

//     unsafe fn validate_code(&self, offset: u16) {
//         assert!(offset.is_multiple_of(8), "{offset} is not aligned to 8");
//         let idx = offset as usize/8;
//         assert!(matches!(self.gdtr.get().get(idx), Desc::Code(_)), "gdt[{idx}] is not CodeDesc");
//     }
//     unsafe fn validate_data(&self, offset: u16) {
//         assert!(offset.is_multiple_of(8), "{offset} is not aligned to 8");
//         let idx = offset as usize/8;
//         assert!(matches!(self.gdtr.get().get(idx), Desc::Data(_)), "gdt[{idx}] is not DataDesc");
//     }
// }

