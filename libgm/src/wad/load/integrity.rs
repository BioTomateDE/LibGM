// SPDX-License-Identifier: GPL-3.0-only
use std::fmt::Display;
use std::fmt::UpperHex;

use crate::gml::instruction::DataType;
use crate::prelude::*;
use crate::wad::GMVersion;
use crate::wad::load::reader::DataReader;

impl DataReader<'_, '_> {
    /// Ensures the reader is at the specified position.
    /// This only happens if `options.verify_alignment` is true.
    #[track_caller]
    pub fn assert_pos(&mut self, position: u32, pointer_name: &'static str) -> Result<()> {
        if cfg!(not(feature = "check-integrity")) {
            return Ok(());
        }

        if self.cur_pos == position {
            return Ok(());
        }

        let cur = self.cur_pos;
        let diff = i64::from(position) - i64::from(self.cur_pos);
        self.cur_pos = position;
        self.handle_invalid(format!(
            "{pointer_name} pointer is misaligned: expected position {position} but reader is actually at {cur} (diff: {diff})"
        ))
    }

    pub fn read_gms2_chunk_version(&mut self, desc: &'static str) -> Result<()> {
        if self.version < GMVersion::GMS2 {
            self.handle_invalid(format!("Reading {desc} in pre-GMS2 game"))?;
        }
        let chunk_version = self.read_u32()?;
        self.assert_int(chunk_version, 1, desc)?;
        Ok(())
    }

    /// Returns an error if `reader.options.strict` is
    /// enabled, otherwise only prints a warning log.
    #[inline]
    #[track_caller]
    pub fn handle_invalid(&mut self, message: String) -> Result<()> {
        if self.options.strict {
            Err(Error::new(message))
        } else {
            self.warn(message);
            Ok(())
        }
    }

    #[inline]
    #[track_caller]
    pub fn assert_int<I: Copy + Eq + Display + UpperHex>(
        &mut self,
        actual: I,
        expected: I,
        description: &'static str,
    ) -> Result<()> {
        #[cfg(not(feature = "check-integrity"))]
        return Ok(());

        if expected == actual {
            return Ok(());
        }

        let width = size_of::<I>() * 2;
        self.handle_invalid(format!(
            "Expected {description} to be {expected} but it is actually {actual} \
             (0x{actual:0width$X})",
        ))
    }

    #[inline]
    #[track_caller]
    pub fn assert_bool(
        &mut self,
        actual: bool,
        expected: bool,
        description: &'static str,
    ) -> Result<()> {
        #[cfg(not(feature = "check-integrity"))]
        return Ok(());

        if expected == actual {
            return Ok(());
        }

        self.handle_invalid(format!(
            "Expected {description} to be {expected} but it is actually {actual}",
        ))
    }

    #[inline]
    #[track_caller]
    pub fn assert_data_type(
        &mut self,
        actual: DataType,
        expected: DataType,
        description: &'static str,
    ) -> Result<()> {
        #[cfg(not(feature = "check-integrity"))]
        return Ok(());

        if expected == actual {
            return Ok(());
        }

        self.handle_invalid(format!(
            "Expected {description} Data Type to be {expected:?} but it is actually {actual:?}"
        ))
    }
}
