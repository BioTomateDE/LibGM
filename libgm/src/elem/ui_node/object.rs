// SPDX-License-Identifier: GPL-3.0-only
use crate::elem::GMElement;
use crate::elem::room::RoomGameObject;
use crate::elem::ui_node::flex::FlexInstProperties;
use crate::prelude::*;
use crate::wad::load::reader::DataReader;
use crate::wad::save::writer::DataWriter;

#[derive(Debug, Clone, PartialEq)]
pub struct UIGameObject {
    pub flex_instance_properties: FlexInstProperties,
    pub room_game_object: RoomGameObject,
}

impl GMElement for UIGameObject {
    fn deserialize(reader: &mut DataReader) -> Result<Self> {
        let room_game_object = RoomGameObject::deserialize(reader)?;
        let flex_instance_properties = FlexInstProperties::deserialize(reader)?;
        Ok(Self { flex_instance_properties, room_game_object })
    }

    fn serialize(&self, writer: &mut DataWriter) -> Result<()> {
        writer.write_elem(&self.room_game_object)?;
        writer.write_elem(&self.flex_instance_properties)?;
        Ok(())
    }
}
