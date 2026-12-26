// SPDX-License-Identifier: GPL-3.0-only
use crate::elem::GMElement;
use crate::elem::string::Strings;
use crate::prelude::*;
use crate::wad::load::reader::DataReader;
use crate::wad::save::writer::DataWriter;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OptionConstant {
    pub name: GMRef<String>,
    pub value: GMRef<String>,
}

impl GMElement for OptionConstant {
    fn deserialize(reader: &mut DataReader) -> Result<Self> {
        let name: GMRef<String> = reader.read_gm_string()?;
        let value: GMRef<String> = reader.read_gm_string()?;
        Ok(Self { name, value })
    }

    fn serialize(&self, writer: &mut DataWriter) -> Result<()> {
        writer.write_gm_string(self.name)?;
        writer.write_gm_string(self.value)?;
        Ok(())
    }
}

impl OptionConstant {
    #[must_use]
    pub fn new(name: &str, value: &str, strings: &mut Strings) -> Self {
        Self { name: strings.make(name), value: strings.make(value) }
    }
}
