// SPDX-License-Identifier: GPL-3.0-only
//! Utility for both logging facades (`LoadingOptions.logger` and crate feature `log`).
#![allow(unused_macros, unused_imports)]

/// The severity of a log message.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum LogLevel {
    Info,
    Warn,
}

// These impls are kinda useless cuz people using the `log` feature will probably
// only care about that logging facade, but yk. free impls.
#[cfg(feature = "log")]
impl From<LogLevel> for ::log::Level {
    fn from(log_level: LogLevel) -> Self {
        match log_level {
            LogLevel::Info => Self::Info,
            LogLevel::Warn => Self::Warn,
        }
    }
}

#[cfg(feature = "log")]
impl From<LogLevel> for ::log::LevelFilter {
    fn from(log_level: LogLevel) -> Self {
        match log_level {
            LogLevel::Info => Self::Info,
            LogLevel::Warn => Self::Warn,
        }
    }
}

/// A boxed logger function/closure.
///
/// Don't be confused by the [`Error`]: this closure getting called does not mean that an
/// error occured. I could've used a [`String`] but then there wouldn't be any context chain.
pub type Logger = Box<dyn FnMut(crate::Error, LogLevel) + core::panic::RefUnwindSafe>;

/// The logger used by `LoadingOptions::default`.
///
/// Prints colored output like `[INFO] Example log`.
#[expect(clippy::needless_pass_by_value)]
pub fn default_logger(error: crate::Error, level: LogLevel) {
    match level {
        // Maybe stdout would be better, we're doing stderr for now.
        LogLevel::Info => eprintln!("\x1B[1m[INFO]\x1B[22m {error}"),
        LogLevel::Warn => eprintln!("\x1B[33;1m[WARN]\x1B[22m {error}\x1B0m"),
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
