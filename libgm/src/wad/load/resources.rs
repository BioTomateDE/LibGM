// SPDX-License-Identifier: GPL-3.0-only
use std::collections::HashMap;

use crate::elem::GMResourceByID;
use crate::elem::texture_page_item::TexturePageItem;
use crate::prelude::*;
use crate::util::fmt::typename;
use crate::wad::GMRef;
use crate::wad::load::reader::DataReader;

impl<'data> DataReader<'data, '_> {
    /// Read a standard GameMaker string reference.
    pub fn read_gm_string(&mut self) -> Result<GMRef<String>> {
        if let Some(ret) = self.read_gm_string_opt().transpose() {
            ret
        } else {
            bail!("Expected non-null string pointer at position {}", self.cur_pos);
        }
    }

    /// Read a standard GameMaker string reference, returning [`None`] for null pointers.
    pub fn read_gm_string_opt(&mut self) -> Result<Option<GMRef<String>>> {
        let occurrence_position = self.read_u32().ctx("reading string pointer")?;
        if occurrence_position == 0 {
            return Ok(None);
        }

        let map: &HashMap<u32, GMRef<String>> = &self.string_occurrences;
        if let Some(&strg_ref) = map.get(&occurrence_position) {
            return Ok(Some(strg_ref));
        }

        Err(err!(
            "Could not read string with occurrence position {} at pointer position {} because it \
             doesn't exist in the occurrence map with {} items",
            occurrence_position,
            self.cur_pos - 4,
            map.len(),
        ))
    }

    pub fn force_read_string(&mut self) -> Result<&'data str> {
        let string_pos = self.read_u32()?;
        if string_pos == 0 {
            return Ok("");
        }
        if string_pos < self.string_chunk.start_pos {
            bail!("Invalid string position {string_pos}");
        }

        let chunk = self.chunk;
        let pos = self.cur_pos;
        self.chunk = self.string_chunk;
        self.cur_pos = string_pos - 4;

        let len = self.read_u32().ctx("force-reading string length")?;
        let bytes = self.read_bytes_dyn(len).ctx("force-reading string")?;
        let string = str::from_utf8(bytes).ctx_any("force-reading string")?;

        self.chunk = chunk;
        self.cur_pos = pos;

        Ok(string)
    }

    pub fn read_gm_texture(&mut self) -> Result<GMRef<TexturePageItem>> {
        if let Some(ret) = self.read_gm_texture_opt().transpose() {
            ret
        } else {
            bail!("Expected non-null texture page item pointer at position {}", self.cur_pos)
        }
    }

    pub fn read_gm_texture_opt(&mut self) -> Result<Option<GMRef<TexturePageItem>>> {
        let occurrence_position = self.read_u32().ctx("reading texture page item pointer")?;
        if occurrence_position == 0 {
            return Ok(None);
        }

        let map: &HashMap<u32, GMRef<TexturePageItem>> = &self.texture_page_item_occurrences;
        if let Some(&tpag_ref) = map.get(&occurrence_position) {
            return Ok(Some(tpag_ref));
        }

        bail!(
            "Could not read texture page item with occurrence position {} at pointer position {} \
             because it doesn't exist in the occurrence map with {} items",
            occurrence_position,
            self.cur_pos - 4,
            map.len(),
        )
    }

    #[inline]
    pub fn read_resource_by_id<T: GMResourceByID>(&mut self) -> Result<GMRef<T>> {
        if let Some(ret) = self.read_resource_by_id_opt().transpose() {
            ret
        } else {
            bail!("Expected non-null {} resource reference by ID", typename::<T>())
        }
    }

    pub fn read_resource_by_id_opt<T: GMResourceByID>(&mut self) -> Result<Option<GMRef<T>>> {
        let ctx = || format!("reading {} resource by ID", typename::<T>());

        let number = self.read_i32().ctx(ctx)?;
        if number == -1 {
            return Ok(None);
        }
        if number < 0 {
            bail!("Negative resource ID {number}")
        } else if let Err(error) = check_resource_limit(number as u32) {
            if self.options.strict {
                return Err(error).ctx(ctx);
            }
            self.warn(error.ctx(ctx));
        }
        Ok(Some(GMRef::from_i32(number)))
    }
}

fn check_resource_limit(number: u32) -> Result<()> {
    // Increase limit if not enough
    const FAILSAFE_COUNT: u32 = 500_000;
    if number < FAILSAFE_COUNT {
        return Ok(());
    }

    let signed = number as i32;
    let comment = if signed < 0 {
        format!(" (presumably {signed} as signed integer)")
    } else {
        String::new()
    };
    bail!("Resource ID {number}{comment} exceeds failsafe limit of {FAILSAFE_COUNT}");
}
