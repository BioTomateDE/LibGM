// SPDX-License-Identifier: GPL-3.0-only

use crate::elem::GMElement;
use crate::elem::texture_page::TexturePage;
use crate::prelude::*;
use crate::wad::GMRef;
use crate::wad::chunk::gm_resource_list_chunk;
use crate::wad::load::reader::DataReader;
use crate::wad::save::writer::DataWriter;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TexturePageItems {
    pub elems: Vec<TexturePageItem>,
}

gm_resource_list_chunk!(TPAG, TexturePageItems, TexturePageItem);

impl GMElement for TexturePageItems {
    fn deserialize(reader: &mut DataReader) -> Result<Self> {
        let pointers: Vec<u32> = reader.read_simple_list()?;
        let mut elems: Vec<TexturePageItem> = Vec::with_capacity(pointers.len());
        if i32::try_from(pointers.len()).is_err() {
            bail!("Too many textures");
        }

        for (i, pointer) in pointers.into_iter().enumerate() {
            reader.cur_pos = pointer;
            reader.texture_page_item_occurrences.insert(pointer, GMRef::from_u32(i as u32));
            elems.push(TexturePageItem::deserialize(reader)?);
        }

        reader.align(4)?;
        Ok(Self { elems })
    }

    fn serialize(&self, writer: &mut DataWriter) -> Result<()> {
        writer.write_pointer_list(&self.elems)?;
        writer.align(4);
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TexturePageItem {
    pub source_x: u16,
    pub source_y: u16,
    pub source_width: u16,
    pub source_height: u16,
    pub target_x: u16,
    pub target_y: u16,
    pub target_width: u16,
    pub target_height: u16,
    pub bounding_width: u16,
    pub bounding_height: u16,
    pub texture_page: GMRef<TexturePage>,
}

impl GMElement for TexturePageItem {
    fn deserialize(reader: &mut DataReader) -> Result<Self> {
        let source_x = reader.read_u16()?;
        let source_y = reader.read_u16()?;
        let source_width = reader.read_u16()?;
        let source_height = reader.read_u16()?;
        let target_x = reader.read_u16()?;
        let target_y = reader.read_u16()?;
        let target_width = reader.read_u16()?;
        let target_height = reader.read_u16()?;
        let bounding_width = reader.read_u16()?;
        let bounding_height = reader.read_u16()?;
        let texture_page_id = reader.read_u16()?;
        let texture_page: GMRef<TexturePage> = GMRef::from_u32(texture_page_id as u32);

        Ok(Self {
            source_x,
            source_y,
            source_width,
            source_height,
            target_x,
            target_y,
            target_width,
            target_height,
            bounding_width,
            bounding_height,
            texture_page,
        })
    }

    fn serialize(&self, writer: &mut DataWriter) -> Result<()> {
        writer.resolve_pointer(self)?;
        writer.write_u16(self.source_x);
        writer.write_u16(self.source_y);
        writer.write_u16(self.source_width);
        writer.write_u16(self.source_height);
        writer.write_u16(self.target_x);
        writer.write_u16(self.target_y);
        writer.write_u16(self.target_width);
        writer.write_u16(self.target_height);
        writer.write_u16(self.bounding_width);
        writer.write_u16(self.bounding_height);
        let Ok(idx) = u16::try_from(self.texture_page.as_u32()) else {
            bail!("Texture page item's texture page reference {:?} is too high", self.texture_page);
        };
        writer.write_u16(idx);
        Ok(())
    }
}
