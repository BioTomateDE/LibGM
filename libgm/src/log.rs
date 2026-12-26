// SPDX-License-Identifier: GPL-3.0-only
//! Utility for both logging facades (`LoadingOptions.logger` and crate feature `log`).
#![allow(unused_macros, unused_imports)]

/// The severity of a log message.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum LogLevel {
    Info,
    Warn,
}

/// A boxed logger function/closure.
pub type Logger = Box<dyn FnMut(crate::Error, LogLevel) + core::panic::RefUnwindSafe>;

/// The logger used by `LoadingOptions::default`.
///
/// Prints colored output like `[INFO] Example log`.
#[expect(clippy::needless_pass_by_value)]
pub fn default_logger(error: crate::Error, level: LogLevel) {
    match level {
        // TODO: should this print to stderr?
        LogLevel::Info => println!("\x1B[1m[INFO]\x1B[22m {}", error.chain()),
        LogLevel::Warn => println!("\x1B[33;1m[WARN]\x1B[22m {}\x1B0m", error.chain()),
    }
}

/// A logger that does nothing.
pub fn noop_logger(_: crate::Error, _: LogLevel) {}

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
