// SPDX-License-Identifier: GPL-3.0-only

use crate::elem::GMElement;
use crate::gml::Code;
use crate::gml::Instruction;
use crate::prelude::*;
use crate::wad::GMRef;
use crate::wad::chunk::gm_asset_list_chunk;
use crate::wad::load::reader::DataReader;
use crate::wad::save::writer::DataWriter;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Scripts {
    pub elems: Vec<Option<Script>>,
}

gm_asset_list_chunk!(SCPT, Scripts, Script);

impl GMElement for Scripts {
    fn deserialize(reader: &mut DataReader) -> Result<Self> {
        let elems: Vec<Option<Script>> = reader.read_pointer_list_opt()?;
        Ok(Self { elems })
    }

    fn serialize(&self, writer: &mut DataWriter) -> Result<()> {
        writer.write_pointer_list_opt(&self.elems)?;
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Script {
    pub name: GMRef<String>,
    pub is_constructor: bool,
    pub code: Option<GMRef<Code>>,
}

impl GMElement for Script {
    fn deserialize(reader: &mut DataReader) -> Result<Self> {
        let name: GMRef<String> = reader.read_gm_string()?;
        let mut code_id: i32 = reader.read_i32()?;
        let mut is_constructor: bool = false;
        if code_id < -1 {
            code_id &= 0x7FFF_FFFF;
            is_constructor = true;
        }
        let code = Some(GMRef::from_i32(code_id));
        Ok(Self { name, is_constructor, code })
    }

    fn serialize(&self, writer: &mut DataWriter) -> Result<()> {
        writer.write_gm_string(self.name)?;
        if self.is_constructor {
            if let Some(code_ref) = self.code {
                writer.write_u32(code_ref.as_u32() | 0x8000_0000);
            } else {
                writer.write_i32(-1);
            }
        } else {
            writer.write_resource_id_opt(self.code);
        }
        Ok(())
    }
}

impl GMData {
    pub fn make_script(&mut self, name: &str, instructions: Vec<Instruction>) -> GMRef<Script> {
        if let Ok(script) = self.scripts.ref_by_name(name, &self.strings) {
            return script;
        }
        self.functions.make(name, &mut self.strings);
        let code = self.make_code(&format!("gml_Script_{name}"), instructions);
        let name = self.strings.make(name);
        let script = Script { name, is_constructor: false, code: Some(code) };
        self.scripts.push(script)
    }
}
