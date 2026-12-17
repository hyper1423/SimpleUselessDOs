extern crate alloc;

use core::ops::ControlFlow::{self, Break, Continue};

use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use crate::io::Read as _;
use crate::io::ansi_escape::CursorUp;
use crate::{print, println};

pub fn main() -> Result<(), i32> {
    loop {
        print!("kernel> ");
        let line = line_edit();
        match execute_cmd(&line) {
            Continue(_) => continue,
            Break(_) => break,
        }
    }
    Ok(())
}

pub fn line_edit() -> String {
    let mut parser = AnsiParser { state: AnsiState::None };
    let mut line = String::new();
    let mut read_buf = [0u8; 256];
    loop {
        let len = crate::io::stdin().read(&mut read_buf).expect("Stdin read failed?");
        let valid_len = match str::from_utf8(&read_buf[..len]) {
            Ok(_) => len,
            Err(e) => e.valid_up_to(),
        };
        
        let append = unsafe { str::from_utf8_unchecked(&read_buf[..valid_len]) };
        let res = parser.apply(&mut line, append);
        if valid_len != len {
            read_buf.copy_within(valid_len..len, 0);
        }
        match res {
            Continue(_) => continue,
            Break(_) => break,
        }
    }
    line
}


enum AnsiState {
    None,
    Esc,
    Csi,
}

struct AnsiParser {
    state: AnsiState
}

impl AnsiParser {
    fn apply(&mut self, s: &mut String, append: &str) -> ControlFlow<()> {
        for ch in append.chars() {
            match self.state {
                AnsiState::None => {
                    match ch {
                        '\x08' => {
                            if s.pop().is_some() { print!("\x08"); }
                        },
                        '\n' => {
                            print!("\n");
                            return Break(());
                        },
                        _ => {
                            s.push(ch);
                            print!("{ch}");
                        },
                    }
                },
                AnsiState::Esc => todo!(),
                AnsiState::Csi => todo!(),
            }
        }
        Continue(())
    }
}

fn execute_cmd(cmd: &str) -> ControlFlow<()> {
    let mut args = cmd.split_whitespace();
    match args.next() {
        Some("help") => {
            println!("  help - show this page");
            println!("  echo <msg> - print <msg> to the console");
            println!("  exit - exit the shell");
            println!()
        },
        Some("echo") => {
            println!("{}", args.collect::<Vec<_>>().join(" "));
        },
        Some("exit") => {
            Break(())?
        },
        Some(c) => {
            println!("Unknown command \"{c}\"");
        },
        None => {},
    }
    Continue(())
}