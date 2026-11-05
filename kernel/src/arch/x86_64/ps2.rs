use crate::arch::x86_64::scancode::ScanCode;
use crate::arch::x86_64::{asm::*, vga::VgaTty};
use crate::utils::sync::SpinOnce;

struct Ps2Controller {
    _priv: ()
}

#[derive(Debug)]
pub enum Ps2Error {
    Timeout
}

static PS2_INIT: SpinOnce = SpinOnce::new();

impl Ps2Controller {
    const STATUS_OUTPUT_BUFFER_FULL: u8 = 1 << 0;
    const STATUS_INPUT_BUFFER_FULL: u8 = 1 << 1;

    pub fn take() -> Option<Self> {
        let mut value = None;
        PS2_INIT.call_once(|| {
            value = Some(Ps2Controller { _priv: () });
        });
        value
    }

    pub fn read_status(&self) -> u8 {
        unsafe { inb(0x64) }
    }

    pub fn is_read_ready(&self) -> bool {
        (self.read_status() & Self::STATUS_OUTPUT_BUFFER_FULL) != 0
    }

    pub fn is_write_ready(&self) -> bool {
        (self.read_status() & Self::STATUS_INPUT_BUFFER_FULL) == 0
    }

    pub fn send_cmd(&mut self, cmd: u8, data: Option<u8>, timeout: Option<usize>) -> Result<(), Ps2Error> {
        self.wait(|| self.is_write_ready(), timeout)?;
        unsafe { outb(0x64, cmd); }
        if let Some(data) = data { self.write_data(data, timeout)?; }
        Ok(())
    }

    pub fn write_data(&mut self, data: u8, timeout: Option<usize>) -> Result<(), Ps2Error> {
        self.wait(|| self.is_write_ready(), timeout)?;
        unsafe { outb(0x60, data); }
        Ok(())
    }

    pub fn read_data(&self, timeout: Option<usize>) -> Result<u8, Ps2Error> {
        self.wait(|| self.is_read_ready(), timeout)?;
        unsafe { Ok(inb(0x60)) }
    }

    pub fn send_cmd_wait_resp(&mut self, cmd: u8, data: Option<u8>, timeout: Option<usize>) -> Result<u8, Ps2Error> {
        self.send_cmd(cmd, data, timeout)?;
        self.read_data(timeout)
    }

    fn wait<F: Fn() -> bool>(&self, f: F, timeout: Option<usize>) -> Result<(), Ps2Error> {
        let mut attempts = 0;
        while !f() {
            if let Some(timeout) = timeout {
                attempts += 1;
                if attempts >= timeout { return Err(Ps2Error::Timeout); }
            }
        }
        Ok(())
    }
}

use core::fmt::Write;

pub fn test(tty: &mut VgaTty) {
    let mut ps2_ctrl = Ps2Controller::take().unwrap();
    writeln!(tty, "status: {:08b}", ps2_ctrl.read_status()).unwrap();
    writeln!(tty, "result: {:#x}", ps2_ctrl.send_cmd_wait_resp(0xAA, None, Some(1024)).unwrap()).unwrap();
    writeln!(tty, "result: {:#x}", ps2_ctrl.send_cmd_wait_resp(0xAB, None, Some(1024)).unwrap()).unwrap();
    ps2_ctrl.send_cmd(0xAE, None, Some(1024)).unwrap();

    
    // disable scancode translation
    let ctrl_byte = ps2_ctrl.send_cmd_wait_resp(0x20, None, None).unwrap();
    writeln!(tty, "ctrl byte: {:#010b}", ctrl_byte).unwrap();
    ps2_ctrl.send_cmd(0x60, Some(ctrl_byte & !(1 << 6)), None).unwrap();
    let ctrl_byte = ps2_ctrl.send_cmd_wait_resp(0x20, None, None).unwrap();
    writeln!(tty, "ctrl byte (after): {:#010b}", ctrl_byte).unwrap();


    ps2_ctrl.write_data(0xF0, None).unwrap();
    ps2_ctrl.write_data(1, None).unwrap();
    // ps2_ctrl.write_data(0xFE, None).unwrap();
    writeln!(tty, "written back: {:#x}", ps2_ctrl.read_data(None).unwrap()).unwrap();
    writeln!(tty, "written back: {:#x}", ps2_ctrl.read_data(None).unwrap()).unwrap();
    // writeln!(tty, "written back: {:#x}", ps2_ctrl.read_data(None).unwrap()).unwrap();
    
    writeln!(tty, "status2: {:08b}", ps2_ctrl.read_status()).unwrap();
    loop {
        // writeln!(tty, "resp: {:#x}", ps2_ctrl.read_data(None).unwrap()).unwrap();
        let keyraw = ps2_ctrl.read_data(None).unwrap();
        let key = ScanCode::try_from(keyraw as usize);
        writeln!(tty, "resp: {:#x} = {:?}", keyraw, key).unwrap();
        // writeln!(tty, "resp: unknown").unwrap();
        // if let key = Ok(key) {
        // } else {
        // }
    }
}





// 혹시 PS/2 말고 PS가 필요하시다면 이것도 있습니다
#[allow(unused)]
fn ps() {
    let mut seg = Ps::new();
    seg.update(1, 2);
    seg.query(0, 1);
}
struct Ps {
    tree: [i32; Self::LEAF*2]
}

impl Ps {
    const LEAF: usize = 1 << 20;
    
    pub const fn new() -> Self {
        Self { tree: [0; Self::LEAF*2] }
    }

    pub fn query(&self, mut l: usize, mut r: usize) -> i32 {
        l += Self::LEAF; r += Self::LEAF;

        let mut res = 0;
        while l <= r {
            if (l & 1) == 0 { res += self.tree[l]; l += 1; }
            if (r & 1) == 1 { res += self.tree[r]; r -= 1; }
            l >>= 1; r >>= 1;
        }

        return res;
    }

    pub fn update(&mut self, mut i: usize, x: i32) {
        i += Self::LEAF;

        self.tree[i] += x;
        i >>= 1;
        while i >= 1 {
            self.tree[i] += x;
            i >>= 1;
        }
    }
}