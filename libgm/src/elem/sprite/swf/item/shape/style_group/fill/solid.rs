// SPDX-License-Identifier: GPL-3.0-only
use crate::elem::GMElement;
use crate::prelude::*;
use crate::wad::load::reader::DataReader;
use crate::wad::save::writer::DataWriter;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SolidData {
    pub red: u8,
    pub green: u8,
    pub blue: u8,
    pub alpha: u8,
}

impl GMElement for SolidData {
    fn deserialize(reader: &mut DataReader) -> Result<Self> {
        let red = reader.read_u8()?;
        let green = reader.read_u8()?;
        let blue = reader.read_u8()?;
        let alpha = reader.read_u8()?;
        Ok(Self { red, green, blue, alpha })
    }

    fn serialize(&self, writer: &mut DataWriter) -> Result<()> {
        writer.write_u8(self.red);
        writer.write_u8(self.green);
        writer.write_u8(self.blue);
        writer.write_u8(self.alpha);
        Ok(())
    }
}
