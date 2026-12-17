use crate::{drivers::ps2::get_ps2_controller, io::{log, scancode::ScanCode}, utils::sync::take_once};

// enum KeyboardState {
//     Done(usize),
//     MaybeDouble(usize),
//     MaybeTriple(usize),
// }
// use KeyboardState::*;

#[derive(Debug)]
pub struct Ps2Keyboard {
    current: u64,
    pending: usize,
}

impl Ps2Keyboard {
    pub const fn new() -> Self {
        Self { current: 0, pending: 1, }
    }

    pub fn read_key(&mut self) -> Option<ScanCode> {
        let code = get_ps2_controller().read_data();
        self.current = (self.current << 8) + code as u64;
        self.pending -= 1;

        let full = self.proceed()?;
        match ScanCode::try_from_repr(full) {
            Ok(x) => Some(x),
            Err(_) => {
                log::error!("WTF");
                None
            }
        }
    }

    /// FSMgrave route
    /// ```text
    /// +--------------------------------------------------+
    /// |                                                  |
    /// |    Stop                               ❤︎ Proceed |
    /// |                                                  |
    /// +--------------------------------------------------+
    /// ```
    fn proceed(&mut self) -> Option<u64> {
        if self.pending > 0 { return None; }

        match self.current {
            0xE0 => { self.pending = 1; None } // Double byte
            0xE1 => { self.pending = 2; None } // Triple byte

            0xE02A => { self.pending = 2; None } // PrtScrUp
            0xE0B7 => { self.pending = 2; None } // PrtScrDown

            0xE11D45 => { self.pending = 3; None } // PauseDown

            _ => { Some(self.end_of_key()) }
        }
    }

    fn end_of_key(&mut self) -> u64 {
        self.pending = 1;
        let tmp = self.current;
        self.current = 0;
        tmp
    }
}