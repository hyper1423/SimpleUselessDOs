use core::fmt::Write;

macro_rules! display {
    ($T:ident; |$f:ident| $fmt:expr) => {
        impl core::fmt::Display for $T {
            fn fmt(&self, $f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
                $fmt
            }
        }
    };
}

#[derive(Debug)] pub struct Backspace;
display!(Backspace; |f| f.write_char('\x08'));
#[derive(Debug)] pub struct CursorUp;
display!(CursorUp; |f| f.write_str("\x1B[A"));