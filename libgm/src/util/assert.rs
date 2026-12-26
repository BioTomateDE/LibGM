// SPDX-License-Identifier: GPL-3.0-only
use std::fmt::Display;
use std::fmt::UpperHex;

use crate::prelude::*;

pub fn assert_int<I: Copy + Eq + Display + UpperHex>(
    actual: I,
    expected: I,
    description: &'static str,
) -> Result<()> {
    #[cfg(not(feature = "check-integrity"))]
    {
        return Ok(());
    }

    if expected == actual {
        return Ok(());
    }

    let width = size_of::<I>() * 2;
    bail!(
        "Expected {description} to be {expected} but it is actually {actual} (0x{actual:0width$X})"
    );
}

// More stuff available in `DataReader::assert_x`
