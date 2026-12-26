// SPDX-License-Identifier: GPL-3.0-only
use crate::elem::GMElement;
use crate::elem::particle_system::ParticleSystem;
use crate::prelude::*;
use crate::wad::GMRef;
use crate::wad::load::reader::DataReader;
use crate::wad::save::writer::DataWriter;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KParticle {
    pub particle: GMRef<ParticleSystem>,
}

impl GMElement for KParticle {
    fn deserialize(reader: &mut DataReader) -> Result<Self> {
        let particle: GMRef<ParticleSystem> = reader.read_resource_by_id()?;
        Ok(Self { particle })
    }

    fn serialize(&self, writer: &mut DataWriter) -> Result<()> {
        writer.write_resource_id(self.particle);
        Ok(())
    }
}
