#[macro_export]
macro_rules! print {
    ($($arg:tt)*) => {{
        use core::fmt::Write;
        let _ = write!($crate::io::stdio::stdout(), $($arg)*);
    }};
}
pub use print;

#[macro_export]
macro_rules! println {
    () => {{ print!("\n"); }};
    ($($arg:tt)*) => {{
        use core::fmt::Write;
        let _ = writeln!($crate::io::stdio::stdout(), $($arg)*);
    }};
}
pub use println;

#[macro_export]
macro_rules! info {
    ($($arg:tt)*) => {{
        $crate::println!("[ INFO ] : {}", format_args!($($arg)*));
    }};
}
pub use info;

#[macro_export]
macro_rules! warn {
    ($($arg:tt)*) => {{
        $crate::println!("[ WARN ] : {}", format_args!($($arg)*));
    }};
}
pub use crate::warn;

#[macro_export]
macro_rules! error {
    ($($arg:tt)*) => {{
        $crate::println!("[ ERROR ] : {}", format_args!($($arg)*));
    }};
}
pub use crate::error;