// SPDX-License-Identifier: GPL-3.0-only
use crate::elem::GMElement;
use crate::elem::room;
use crate::elem::ui_node::flex::FlexInstProperties;
use crate::prelude::*;
use crate::wad::load::reader::DataReader;
use crate::wad::save::writer::DataWriter;

#[derive(Debug, Clone, PartialEq)]
pub struct TextItemInstance {
    pub flex_instance_properties: FlexInstProperties,
    pub text_item_instance: room::layer::assets::TextItemInstance,
}

impl GMElement for TextItemInstance {
    fn deserialize(reader: &mut DataReader) -> Result<Self> {
        let text_item_instance = room::layer::assets::TextItemInstance::deserialize(reader)?;
        let flex_instance_properties = FlexInstProperties::deserialize(reader)?;
        Ok(Self { flex_instance_properties, text_item_instance })
    }

    fn serialize(&self, writer: &mut DataWriter) -> Result<()> {
        writer.write_elem(&self.text_item_instance)?;
        writer.write_elem(&self.flex_instance_properties)?;
        Ok(())
    }
}
