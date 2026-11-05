// #[macro_export]
macro_rules! enum_with_match {
    ($(#[$attr:meta])* pub enum $enum_name:ident { $($name:ident $(= $value:expr)?),* $(,)? }) => {
        $(#[$attr])*
        pub enum $enum_name {
            $($name $(= $value)?),*
        }

        impl $enum_name {
            #[allow(nonstandard_style)]
            pub const fn try_from_usize(value: usize) -> Result<Self, ()> {
                $(const $name: usize = $enum_name::$name as usize;)*
                match value {
                    $($name => Ok($enum_name::$name),)*
                    _ => Err(()),
                }
            }
        }
    }
}

pub(crate) use enum_with_match;

// #[proc_macro_derive(EnumMatch)]
// pub fn derive_enum_match() {

// }