// SPDX-License-Identifier: GPL-3.0-only
//! Contains trait to help (de)serialize C-like GameMaker enums.
use core::fmt::Debug;
use core::hash::Hash;

use crate::prelude::*;
use crate::util::fmt::typename;

/// Trait to help (de)serialize C-like GameMaker enums.
///
/// Only [`i32`] repr is supported.
#[expect(private_bounds, reason = "seal")]
pub trait GMEnum: Sealed + Copy + Eq + Hash + Debug {
    /// Converts the [`i32`] to an enum, returning [`None`] on failure.
    #[must_use]
    #[doc(hidden)]
    fn try_from_i32(integer: i32) -> Option<Self>;

    /// Converts the [`i32`] to an enum, returning a helpful error message on failure.
    fn from_i32(integer: i32) -> Result<Self> {
        Self::try_from_i32(integer).ok_or_else(|| {
            err!("Invalid {} enum value {} (0x{:08X})", typename::<Self>(), integer, integer)
        })
    }

    /// Converts the enum to an [`i32`].
    #[must_use]
    fn as_i32(self) -> i32;
}

pub(crate) trait Sealed {}

macro_rules! gm_enum {
    ($(#[$meta:meta])* $name:ident { $( $(#[$vmeta:meta])* $variant:ident = $int:literal, )+  } ) => {
        $(#[$meta])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
        pub enum $name {
            $( $(#[$vmeta])* $variant, )+
        }

        impl crate::gm_enum::Sealed for $name {}
        impl crate::gm_enum::GMEnum for $name {
            fn try_from_i32(integer: i32) -> Option<Self> {
                match integer {
                    $( $int => Some(Self::$variant), )+
                    _ => None,
                }
            }

            fn as_i32(self) -> i32 {
                match self {
                    $( Self::$variant => $int, )+
                }
            }
        }
    };
}

pub(crate) use gm_enum;
