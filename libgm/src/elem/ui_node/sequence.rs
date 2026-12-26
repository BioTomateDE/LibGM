// SPDX-License-Identifier: GPL-3.0-only
use crate::elem::GMElement;
use crate::elem::room;
use crate::elem::ui_node::flex::FlexInstProperties;
use crate::prelude::*;
use crate::wad::load::reader::DataReader;
use crate::wad::save::writer::DataWriter;

#[derive(Debug, Clone, PartialEq)]
pub struct SequenceInstance {
    pub flex_instance_properties: FlexInstProperties,
    pub sequence_instance: room::layer::assets::SequenceInstance,
}

impl GMElement for SequenceInstance {
    fn deserialize(reader: &mut DataReader) -> Result<Self> {
        let sequence_instance = room::layer::assets::SequenceInstance::deserialize(reader)?;
        let flex_instance_properties = FlexInstProperties::deserialize(reader)?;
        Ok(Self { flex_instance_properties, sequence_instance })
    }

    fn serialize(&self, writer: &mut DataWriter) -> Result<()> {
        writer.write_elem(&self.sequence_instance)?;
        writer.write_elem(&self.flex_instance_properties)?;
        Ok(())
    }
}
