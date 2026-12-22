#![allow(unused_macros, unused_imports)]

macro_rules! trace {
    ($($arg:tt)*) => {
        #[cfg(feature = "log")]
        ::log::trace!($($arg)*)
    };
}
pub(crate) use trace;

macro_rules! debug {
    ($($arg:tt)*) => {
        #[cfg(feature = "log")]
        ::log::debug!($($arg)*)
    };
}
pub(crate) use debug;

macro_rules! info {
    ($($arg:tt)*) => {
        #[cfg(feature = "log")]
        ::log::info!($($arg)*)
    };
}
pub(crate) use info;

macro_rules! warn_ {
    ($($arg:tt)*) => {
        #[cfg(feature = "log")]
        ::log::warn!($($arg)*)
    };
}
pub(crate) use warn_ as warn;

macro_rules! error {
    ($($arg:tt)*) => {
        #[cfg(feature = "log")]
        ::log::error!($($arg)*)
    };
}
pub(crate) use error;
