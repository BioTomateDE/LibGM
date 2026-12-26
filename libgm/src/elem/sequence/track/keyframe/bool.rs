// SPDX-License-Identifier: GPL-3.0-only
use crate::elem::GMElement;
use crate::prelude::*;
use crate::wad::load::reader::DataReader;
use crate::wad::save::writer::DataWriter;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KBool {
    pub boolean: bool,
}

impl GMElement for KBool {
    fn deserialize(reader: &mut DataReader) -> Result<Self> {
        let boolean = reader.read_bool32()?;
        Ok(Self { boolean })
    }

    fn serialize(&self, writer: &mut DataWriter) -> Result<()> {
        writer.write_bool32(self.boolean);
        Ok(())
    }
}
