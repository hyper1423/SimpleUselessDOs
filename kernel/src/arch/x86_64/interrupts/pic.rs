use crate::{arch::x86_64::asm::{cli, inb, outb, sti}, utils::sync::{LockGuard, SpinLock, SpinOnceLock, take_once}};

#[derive(Debug)]
pub struct Pic8259 {
    _priv: ()
}

take_once!(Pic8259 {
    _priv: (),
});

impl Pic8259 {
    const MASTER_CMD: u16 = 0x0020;
    const MASTER_DATA: u16 = 0x0021;
    const SLAVE_CMD: u16 = 0x00A0;
    const SLAVE_DATA: u16 = 0x00A1;

    pub unsafe fn remap(&mut self, master_offset: u8, slave_offset: u8) {
        // SAFETY: https://www.brokenthorn.com/Resources/OSDevPic.html
        unsafe {
            // ICW1: start initializing
            // ICW4 expected | no slave | 0 | level triggered | 1 | 0 | 0 | 0
            outb(Self::MASTER_CMD, 0b00010001); // we do use ICW4
            outb(Self::SLAVE_CMD, 0b00010001);  // same for slave

            // ICW2: offset in IDT
            outb(Self::MASTER_DATA, master_offset); // master_offset..master_offset+8
            outb(Self::SLAVE_DATA, slave_offset);   // slave_offset..slave_offset+8

            // ICW3: slave connected through which IRQ line (= 2 in x86)
            const CASCADE_IRQ: u8 = 2;
            outb(Self::MASTER_DATA, 1 << CASCADE_IRQ);  // master accepts as bit position
            outb(Self::SLAVE_DATA, CASCADE_IRQ);        // slave accepts as number
            
            // ICW4: operation mode
            // x86 mode | auto EoI | is buffer master (if buffered) | buffered | special fully nested mode | 0 | 0 | 0
            outb(Self::MASTER_DATA, 0b00000001);    // just x86
            outb(Self::SLAVE_DATA, 0b00000001);     // just x86
        }
    }

    /// Equivalent to sti
    pub fn enable(&mut self) { unsafe { sti(); } }
    /// Equivalent to cli
    pub fn disable(&mut self) { unsafe { cli(); } }

    pub fn get_mask(&self) -> u16 {
        ((self.get_mask_slave() as u16) << 8) | self.get_mask_master() as u16
    }
    pub fn get_mask_master(&self) -> u8 {
        // SAFETY: see 8259 docs
        unsafe { inb(Self::MASTER_DATA) }
    }
    pub fn get_mask_slave(&self) -> u8 {
        // SAFETY: see 8259 docs
        unsafe { inb(Self::SLAVE_DATA) }
    }

    pub fn set_mask(&mut self, mask: u16) {
        self.set_mask_master(mask as u8);
        self.set_mask_master((mask >> 8) as u8);
    }
    pub fn set_mask_master(&mut self, mask: u8) {
        // SAFETY: see 8259 docs
        unsafe { outb(Self::MASTER_DATA, mask); }
    }
    pub fn set_mask_slave(&mut self, mask: u8) {
        // SAFETY: see 8259 docs
        unsafe { outb(Self::SLAVE_DATA, mask); }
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
            outb(Self::MASTER_CMD, Self::CMD_READ_IRR);
            outb(Self::SLAVE_CMD, Self::CMD_READ_IRR);
            inb(Self::MASTER_CMD) as u16 
                | ((inb(Self::SLAVE_CMD) as u16) << 8)
        }
    }
    pub fn get_isr(&self) -> u16 {
        // SAFETY: see 8259 docs
        unsafe {
            outb(Self::MASTER_CMD, Self::CMD_READ_ISR);
            outb(Self::SLAVE_CMD, Self::CMD_READ_ISR);
            inb(Self::MASTER_CMD) as u16 
                | ((inb(Self::SLAVE_CMD) as u16) << 8)
        }
    }

    /// don't call this manually
    unsafe fn send_eoi_master(&mut self) {
        // SAFETY: the caller ensures this EOI is well-timed
        unsafe { outb(Self::MASTER_CMD, 0x20); }
    }
    /// don't call this manually
    unsafe fn send_eoi_slave(&mut self) {
        // SAFETY: the caller ensures this EOI is well-timed
        unsafe { outb(Self::SLAVE_CMD, 0x20); }
    }
}

struct IrqContext<'a> {
    pic: &'a mut Pic8259,
    irq: u8,
}

impl IrqContext<'_> {
}

impl Drop for IrqContext<'_> {
    fn drop(&mut self) {
        if self.irq == 7 || self.irq == 15 {
            // 7 or 15 may be spurious IRQs... or not
            if (self.pic.get_isr() & (1 << self.irq)) == 0 {
                // spurious (not present in ISR)
                return
            }
        }

        // SAFETY: no other IRQs are running at the moment because self.pic is &mut
        unsafe {
            self.pic.send_eoi_master();
            if self.irq >= 8 { self.pic.send_eoi_slave(); } // cascade
        }
    }
}

static PIC: SpinOnceLock<SpinLock<Pic8259>> = SpinOnceLock::new();

pub fn register_pic(pic: Pic8259) {
    PIC.set(SpinLock::new(pic)).expect("PIC is already set");
}

pub fn lock_pic() -> LockGuard<'static, Pic8259> {
    PIC.get().expect("PIC is not registered").lock()
}

fn pic_interrupt(idx: usize) {
    let pic = lock_pic();    
}
