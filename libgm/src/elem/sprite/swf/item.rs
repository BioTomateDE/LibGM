// SPDX-License-Identifier: GPL-3.0-only
pub mod bitmap;
pub mod shape;
pub mod subshape;

use crate::prelude::*;
use crate::wad::elem::GMElement;
use crate::wad::load::reader::DataReader;
use crate::wad::save::writer::DataWriter;

#[derive(Debug, Clone, PartialEq)]
pub struct Item {
    pub id: i32,
    pub item_data: ItemData,
}

impl GMElement for Item {
    fn deserialize(reader: &mut DataReader) -> Result<Self> {
        let item_type = reader.read_i32()?;
        let id = reader.read_i32()?;
        let item_data: ItemData = match item_type {
            1 => ItemData::ItemShape(shape::ShapeData::deserialize(reader)?),
            2 => ItemData::ItemBitmap(bitmap::BitmapData::deserialize(reader)?),
            3 => ItemData::ItemFont,
            4 => ItemData::ItemTextField,
            5 => ItemData::ItemSprite,
            _ => bail!(
                "Invalid YYSWF Item Type {0} (0x{0:08X}) at position {1} while deserializing Sprite YYSWF Item",
                item_type,
                reader.cur_pos,
            ),
        };
        Ok(Self { id, item_data })
    }

    fn serialize(&self, writer: &mut DataWriter) -> Result<()> {
        writer.write_i32(match &self.item_data {
            ItemData::ItemShape(_) => 1,
            ItemData::ItemBitmap(_) => 2,
            ItemData::ItemFont => 3,
            ItemData::ItemTextField => 4,
            ItemData::ItemSprite => 5,
        });
        writer.write_i32(self.id);
        match &self.item_data {
            ItemData::ItemShape(shape_data) => writer.write_elem(shape_data)?,
            ItemData::ItemBitmap(bitmap_data) => writer.write_elem(bitmap_data)?,
            ItemData::ItemFont | ItemData::ItemTextField | ItemData::ItemSprite => {}
        }
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum ItemData {
    ItemShape(shape::ShapeData<subshape::SubshapeData>),
    ItemBitmap(bitmap::BitmapData),
    ItemFont,
    ItemTextField,
    ItemSprite,
}
