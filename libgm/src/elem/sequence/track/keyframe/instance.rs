// SPDX-License-Identifier: GPL-3.0-only
use crate::elem::GMElement;
use crate::elem::game_object::GameObject;
use crate::prelude::*;
use crate::wad::GMRef;
use crate::wad::load::reader::DataReader;
use crate::wad::save::writer::DataWriter;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KInstance {
    pub game_object: GMRef<GameObject>,
}

impl GMElement for KInstance {
    fn deserialize(reader: &mut DataReader) -> Result<Self> {
        let game_object: GMRef<GameObject> = reader.read_resource_by_id()?;
        Ok(Self { game_object })
    }

    fn serialize(&self, writer: &mut DataWriter) -> Result<()> {
        writer.write_resource_id(self.game_object);
        Ok(())
    }
}
