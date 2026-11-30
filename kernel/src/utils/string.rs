macro_rules! concatln {
    ($first:expr $(,)?) => {
        $first
    };
    ($first:expr $(, $suff:expr)* $(,)?) => {
        concat!($first, "\n", concatln!($($suff,)*))
    };
}

pub(crate) use concatln;


static asdf: &'static str = concatln!("a", "b", "c");