pub mod tty;
pub mod log;
pub mod scancode;

mod stdio;
pub use stdio::*;

#[derive(Debug)]
pub struct Error;
pub type Result<T> = core::result::Result<T, Error>;