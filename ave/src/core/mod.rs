pub mod log;

macro_rules! static_assert {
    ($cond:expr $(, $msg:literal)?) => {
        const _: () = assert!($cond $(, $msg)?);
    };
}
pub(crate) use static_assert;
