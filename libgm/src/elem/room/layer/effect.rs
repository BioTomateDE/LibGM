// SPDX-License-Identifier: GPL-3.0-only

use crate::elem::GMElement;
use crate::gm_enum::gm_enum;
use crate::prelude::*;
use crate::wad::load::reader::DataReader;
use crate::wad::save::writer::DataWriter;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Effect {
    pub effect_type: Option<GMRef<String>>,
    pub properties: Vec<EffectProperty>,
}

impl GMElement for Effect {
    fn deserialize(reader: &mut DataReader) -> Result<Self> {
        // {~~} dont serialize_old if >= 2022.1??
        let effect_type = reader.read_gm_string_opt()?;
        let properties: Vec<EffectProperty> = reader.read_simple_list()?;
        Ok(Self { effect_type, properties })
    }

    fn serialize(&self, writer: &mut DataWriter) -> Result<()> {
        writer.write_gm_string_opt(self.effect_type)?;
        writer.write_simple_list(&self.properties)?;
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EffectProperty {
    pub kind: PropertyKind,
    pub name: GMRef<String>,
    pub value: GMRef<String>,
}

impl GMElement for EffectProperty {
    fn deserialize(reader: &mut DataReader) -> Result<Self> {
        let kind: PropertyKind = reader.read_enum()?;
        let name: GMRef<String> = reader.read_gm_string()?;
        let value: GMRef<String> = reader.read_gm_string()?;
        Ok(Self { kind, name, value })
    }

    fn serialize(&self, writer: &mut DataWriter) -> Result<()> {
        writer.write_enum(self.kind);
        writer.write_gm_string(self.name)?;
        writer.write_gm_string(self.value)?;
        Ok(())
    }
}

gm_enum!(PropertyKind {
    Real = 0,
    Color = 1,
    Sampler = 2,
});
