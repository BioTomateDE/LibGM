// SPDX-License-Identifier: GPL-3.0-only
use crate::elem::GMElement;
use crate::elem::room;
use crate::elem::ui_node::flex::FlexInstProperties;
use crate::prelude::*;
use crate::wad::load::reader::DataReader;
use crate::wad::save::writer::DataWriter;

#[derive(Debug, Clone, PartialEq)]
pub struct SpriteInstance {
    pub flex_instance_properties: FlexInstProperties,
    pub sprite_instance: room::layer::assets::SpriteInstance,
}

impl GMElement for SpriteInstance {
    fn deserialize(reader: &mut DataReader) -> Result<Self> {
        let sprite_instance = room::layer::assets::SpriteInstance::deserialize(reader)?;
        let flex_instance_properties = FlexInstProperties::deserialize(reader)?;
        Ok(Self { flex_instance_properties, sprite_instance })
    }

    fn serialize(&self, writer: &mut DataWriter) -> Result<()> {
        writer.write_elem(&self.sprite_instance)?;
        writer.write_elem(&self.flex_instance_properties)?;
        Ok(())
    }
}
