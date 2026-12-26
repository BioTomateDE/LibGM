// SPDX-License-Identifier: GPL-3.0-only
pub mod bitmap;
pub mod shape;
pub mod subshape;

use crate::elem::GMElement;
use crate::prelude::*;
use crate::wad::load::reader::DataReader;
use crate::wad::save::writer::DataWriter;

#[derive(Debug, Clone, PartialEq)]
pub struct SwfItem {
    pub id: i32,
    pub item_data: SwfItemData,
}

impl GMElement for SwfItem {
    fn deserialize(reader: &mut DataReader) -> Result<Self> {
        let item_type = reader.read_i32()?;
        let id = reader.read_i32()?;
        let item_data: SwfItemData = match item_type {
            1 => SwfItemData::ItemShape(shape::ShapeData::deserialize(reader)?),
            2 => SwfItemData::ItemBitmap(bitmap::BitmapData::deserialize(reader)?),
            3 => SwfItemData::ItemFont,
            4 => SwfItemData::ItemTextField,
            5 => SwfItemData::ItemSprite,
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
            SwfItemData::ItemShape(_) => 1,
            SwfItemData::ItemBitmap(_) => 2,
            SwfItemData::ItemFont => 3,
            SwfItemData::ItemTextField => 4,
            SwfItemData::ItemSprite => 5,
        });
        writer.write_i32(self.id);
        match &self.item_data {
            SwfItemData::ItemShape(shape_data) => writer.write_elem(shape_data)?,
            SwfItemData::ItemBitmap(bitmap_data) => writer.write_elem(bitmap_data)?,
            SwfItemData::ItemFont | SwfItemData::ItemTextField | SwfItemData::ItemSprite => {}
        }
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum SwfItemData {
    ItemShape(shape::ShapeData<subshape::SubshapeData>),
    ItemBitmap(bitmap::BitmapData),
    ItemFont,
    ItemTextField,
    ItemSprite,
}
