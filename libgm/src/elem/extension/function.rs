// SPDX-License-Identifier: GPL-3.0-only

use crate::elem::GMElement;
use crate::elem::extension::ExtFileKind;
use crate::gm_enum::gm_enum;
use crate::prelude::*;
use crate::wad::load::reader::DataReader;
use crate::wad::save::writer::DataWriter;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExtFunction {
    pub name: GMRef<String>,
    pub id: u32,
    pub kind: ExtFileKind,
    pub return_type: ExtFuncReturnType,
    pub ext_name: GMRef<String>,
    pub arguments: Vec<ExtFuncArgument>,
}

impl GMElement for ExtFunction {
    fn deserialize(reader: &mut DataReader) -> Result<Self> {
        let name: GMRef<String> = reader.read_gm_string()?;
        let id = reader.read_u32()?;
        let kind: ExtFileKind = reader.read_enum()?; // Assumption; UTMT uses u32
        let return_type: ExtFuncReturnType = reader.read_enum()?;
        let ext_name: GMRef<String> = reader.read_gm_string()?;
        let arguments: Vec<ExtFuncArgument> = reader.read_simple_list()?;
        Ok(Self { name, id, kind, return_type, ext_name, arguments })
    }

    fn serialize(&self, writer: &mut DataWriter) -> Result<()> {
        writer.write_gm_string(self.name)?;
        writer.write_u32(self.id);
        writer.write_enum(self.kind);
        writer.write_enum(self.return_type);
        writer.write_gm_string(self.ext_name)?;
        writer.write_simple_list(&self.arguments)?;
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExtFuncArgument {
    pub return_type: ExtFuncReturnType,
}

impl GMElement for ExtFuncArgument {
    fn deserialize(reader: &mut DataReader) -> Result<Self> {
        let return_type: ExtFuncReturnType = reader.read_enum()?;
        Ok(Self { return_type })
    }

    fn serialize(&self, writer: &mut DataWriter) -> Result<()> {
        writer.write_enum(self.return_type);
        Ok(())
    }
}

gm_enum!(ExtFuncReturnType {
    String = 1,
    Double = 2,
});
