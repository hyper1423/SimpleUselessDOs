macro_rules! count {
    () => { 0usize };
    ($first:expr $(, $suffix:expr)* $(,)?) => { count!($($suffix),*) + 1usize };
}

macro_rules! dupe {
    (const $i:ident: $T:ty; [$($x:expr),+ $(,)?]; $body:block) => {{
        $({ const $i: $T = $x; $body })+
    }};
    (const $i:ident: $T:ty; [$($x:expr),+ $(,)?] * $mul:expr; $body:block) => {{
        $({ const $i: $T = $x * $mul; $body })+
    }};
    (const $i:ident: $T:ty; $base:ident + [$($x:expr),+ $(,)?]; $body:block) => {{
        $({ const $i: $T = $base + $x; $body })+
    }};
    (const $i:ident: $T:ty; $base:ident + [$($x:expr),+ $(,)?] * $mul:expr; $body:block) => {{
        $({ const $i: $T = $base + $x * $mul; $body })+
    }};
}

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
    };
}

pub(crate) use count;
pub(crate) use dupe;
pub(crate) use enum_with_match;