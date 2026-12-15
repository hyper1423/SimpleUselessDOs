use crate::{machine::current::io::pic::*, utils::sync::{LockGuard, SpinLazyLock, SpinLock, take_once}};

#[derive(Debug)]
pub struct Pic8259 {
    // INVARIANTS:
    // Let A = master_offset..master_offset+8
    // Let B = slave_offset..slave_offset+8
    // - x in A is a valid u8
    // - y in B is a valid u8
    // - A intersection B is empty
    master_offset: u8,
    slave_offset: u8,

    // use this to enable/disable
    // int_guard: Option<IntGuard>,
}

take_once!(Pic8259, Pic8259 {
    master_offset: 0,
    slave_offset: 8,
});

impl Pic8259 {
    pub unsafe fn remap(&mut self, master_offset: u8, slave_offset: u8) {
        assert!(master_offset <= u8::MAX - 7, "master_offset out of range");
        assert!(slave_offset <= u8::MAX - 7, "slave_offset out of range");
        assert!(master_offset.abs_diff(slave_offset) >= 8, "master_offset and slave_offset overlaps");

        // SAFETY: https://www.brokenthorn.com/Resources/OSDevPic.html
        unsafe {
            // ICW1: start initializing
            // ICW4 expected | no slave | 0 | level triggered | 1 | 0 | 0 | 0
            write_cmd_master(0b00010001); // we do use ICW4
            write_cmd_slave(0b00010001);  // same for slave

            // ICW2: offset in IDT
            write_data_master(master_offset); // master_offset..master_offset+8
            write_data_slave(slave_offset);   // slave_offset..slave_offset+8

            // ICW3: slave connected through which IRQ line (= 2 in x86)
            const CASCADE_IRQ: u8 = 2;
            write_data_master(1 << CASCADE_IRQ);  // master accepts as bit position
            write_data_slave(CASCADE_IRQ);        // slave accepts as number
            
            // ICW4: operation mode
            // x86 mode | auto EoI | is buffer master (if buffered) | buffered | special fully nested mode | 0 | 0 | 0
            write_data_master(0b00000001);    // just x86
            write_data_slave(0b00000001);     // just x86
        }
        // panic!();

        self.master_offset = master_offset;
        self.slave_offset = slave_offset;
    }

    pub fn current_mapping(&self) -> (u8, u8) { (self.master_offset, self.slave_offset) }

    pub fn get_mapped_idx(&self, idx: usize) -> Option<usize> {
        fn in_range(offset: u8, idx: usize) -> bool {
            (offset..offset+8).contains(&(idx as u8))
        }

        // INVARIANTS: master IRQ ranges and slave IRQ ranges are disjoint
        if in_range(self.master_offset, idx) { Some(idx - self.master_offset as usize) }
        else if in_range(self.slave_offset, idx) { Some(idx - self.slave_offset as usize + 8) }
        else { None }
    }

    pub fn get_unmapped_idx(&self, idx: usize) -> Option<usize> {
        match idx {
            0..8 => Some(self.master_offset as usize + idx),
            8..16 => Some(self.slave_offset as usize + idx),
            _ => None,
        }
    }

    /// Equivalent to sti
    /// # Warning
    /// Before enabling, this PIC must be registered via `register_pic()`. May panic otherwise.
    /// Also, since IRQs use PIC, access to PIC must be `IntGuard`ed separately.
    /// # Safety
    /// This may cause UB such as stack corruption when called unmapped!
    /// For example, unmapped IRQ may raise 0xD which is, unfortunately, also the vector for `#GP`.
    /// Since `#GP` assumes an error code on the stack, which isn't present, the stack is corrupted.
    // pub unsafe fn enable(&mut self) {
    //     assert_eq!(get_current_cpu::<1>().id, 0, "Can be called from CPU0 only");
    //     self.int_guard = None;
    // }
    // /// Clear the interrupt flag.
    // pub fn disable(&mut self) {
    //     assert_eq!(get_current_cpu::<3>().id, 0, "Can be called from CPU0 only");
    //     self.int_guard = Some(IntGuard::new());
    // }

    pub fn get_mask(&self) -> u16 {
        ((self.get_mask_slave() as u16) << 8) | self.get_mask_master() as u16
    }
    pub fn get_mask_master(&self) -> u8 {
        read_data_master()
    }
    pub fn get_mask_slave(&self) -> u8 {
        read_data_slave()
    }

    pub fn set_mask(&mut self, mask: u16) {
        self.set_mask_master(mask as u8);
        self.set_mask_master((mask >> 8) as u8);
    }
    pub fn set_mask_master(&mut self, mask: u8) {
        // SAFETY: see 8259 docs
        unsafe { write_data_master(mask); }
    }
    pub fn set_mask_slave(&mut self, mask: u8) {
        // SAFETY: see 8259 docs
        unsafe { write_data_slave(mask); }
    }

    pub fn get_mask_bit(&mut self, bit: u8) -> bool {
        if bit < 8 {
            (self.get_mask_master() & (1 << bit)) != 0
        } else {
            (self.get_mask_slave() & (1 << (bit - 8))) != 0
        }
    }

    pub fn set_mask_bit(&mut self, bit: u8) {
        assert_ne!(bit, 2, "IRQ 2 is reserved in x86; if you are sure, use set_mask_bit_raw");
        self.set_mask_bit_raw(bit);
    }
    pub fn set_mask_bit_raw(&mut self, bit: u8) {
        if bit < 8 {
            self.set_mask_master(self.get_mask_master() | (1 << bit));
        } else {
            self.set_mask_slave(self.get_mask_slave() | (1 << (bit - 8)));
        }
    }

    pub fn clear_mask_bit(&mut self, bit: u8) {
        assert_ne!(bit, 2, "IRQ 2 is reserved in x86; if you are sure, use clear_mask_bit_raw");
        self.clear_mask_bit_raw(bit);
    }
    pub fn clear_mask_bit_raw(&mut self, bit: u8) {
        if bit < 8 {
            self.set_mask_master(self.get_mask_master() & !(1 << bit));
        } else {
            self.set_mask_slave(self.get_mask_slave() & !(1 << (bit - 8)));
        }
    }

    const CMD_READ_IRR: u8 = 0x0A;
    const CMD_READ_ISR: u8 = 0x0B;

    pub fn get_irr(&self) -> u16 {
        // SAFETY: see 8259 docs
        unsafe {
            write_cmd_master(Self::CMD_READ_IRR);
            write_cmd_slave(Self::CMD_READ_IRR);
            read_cmd_master() as u16 
                | ((read_cmd_slave() as u16) << 8)
        }
    }
    pub fn get_isr(&self) -> u16 {
        // SAFETY: see 8259 docs
        unsafe {
            write_cmd_master(Self::CMD_READ_ISR);
            write_cmd_slave(Self::CMD_READ_ISR);
            read_cmd_master() as u16 
                | ((read_cmd_slave() as u16) << 8)
        }
    }

    /// don't call this manually
    fn send_eoi_master(&mut self) {
        // SAFETY: the caller ensures this EOI is well-timed
        unsafe { write_cmd_master(0x20); }
    }
    /// don't call this manually
    fn send_eoi_slave(&mut self) {
        // SAFETY: the caller ensures this EOI is well-timed
        unsafe { write_cmd_slave(0x20); }
    }
}

#[derive(Debug)]
pub struct IrqContext<'a> {
    pic: LockGuard<'a, Pic8259>,
    irq: u8,
}

impl<'a> IrqContext<'a> {
    pub fn new(pic: LockGuard<'a, Pic8259>, irq: u8) -> Self {
        Self { pic, irq }
    }

    pub fn is_spurious(&self) -> bool {
        if self.irq == 7 || self.irq == 15 {
            // 7 or 15 may be spurious IRQs... or not
            if (self.pic.get_isr() & (1 << self.irq)) == 0 {
                // spurious (not present in ISR)
                return true;
            }
        }
        return false;
    }
}

impl Drop for IrqContext<'_> {
    fn drop(&mut self) {
        // Spurious IRQs don't need EOI
        if self.is_spurious() { return; }

        // No other IRQs are running at the moment because self.pic is &mut
        // (and there is only one PIC in the machine so it's boom boom otherwise)
        self.pic.send_eoi_master();
        if self.irq >= 8 { self.pic.send_eoi_slave(); } // cascade
    }
}

pub static PIC: SpinLazyLock<SpinLock<Pic8259>> = SpinLazyLock::new(|| {
    SpinLock::new(Pic8259::take().expect("PIC is stolen"))
});
