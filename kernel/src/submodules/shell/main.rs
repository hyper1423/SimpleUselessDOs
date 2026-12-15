extern crate alloc;

use alloc::string::String;
use alloc::vec;

use crate::io::Read as _;

pub fn main() -> Result<(), i32> {


    Ok(())
}

pub fn line_edit() -> String {
    loop {
        let mut buf = vec![0u8; 0];
        crate::io::stdin().read(&mut buf).expect("Stdin read failed?");
        let s = match str::from_utf8(&buf) {
            Ok(s) => s,
            // SAFETY: &buf[..e.valid_up_to()] is guaranteed to be valid UTF-8
            Err(e) => unsafe {
                str::from_utf8_unchecked(&buf[..e.valid_up_to()])
            },
        };
        
    }
}