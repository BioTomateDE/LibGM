// SPDX-License-Identifier: GPL-3.0-only
use crate::elem::GMElement;
use crate::prelude::*;
use crate::wad::load::reader::DataReader;
use crate::wad::save::writer::DataWriter;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Moment {
    /// Should be 0 if none, 1 if there's a message
    /// (whatever that means)
    pub internal_count: i32,
    pub event: Option<GMRef<String>>,
}

impl GMElement for Moment {
    fn deserialize(reader: &mut DataReader) -> Result<Self> {
        let internal_count = reader.read_i32()?;
        let event = if internal_count > 0 { Some(reader.read_gm_string()?) } else { None };
        Ok(Self { internal_count, event })
    }

    fn serialize(&self, writer: &mut DataWriter) -> Result<()> {
        writer.write_i32(self.internal_count);
        if self.internal_count > 0 {
            writer.write_gm_string(
                self.event.ok_or("Event string not set for nonzero internal count")?,
            )?;
        }
        // maybe there should be null written if event string not set?
        Ok(())
    }
}
