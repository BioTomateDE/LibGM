// SPDX-License-Identifier: GPL-3.0-only
use crate::elem::GMElement;
use crate::prelude::*;
use crate::util::init::vec_with_capacity;
use crate::wad::load::reader::DataReader;
use crate::wad::save::writer::DataWriter;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KBroadcastMessage {
    pub messages: Vec<GMRef<String>>,
}

impl GMElement for KBroadcastMessage {
    fn deserialize(reader: &mut DataReader) -> Result<Self> {
        let count = reader.read_u32()?;
        let mut messages: Vec<GMRef<String>> = vec_with_capacity(count)?;
        for _ in 0..count {
            messages.push(reader.read_gm_string()?);
        }
        Ok(Self { messages })
    }

    fn serialize(&self, writer: &mut DataWriter) -> Result<()> {
        writer.write_usize(self.messages.len())?;
        for &message in &self.messages {
            writer.write_gm_string(message)?;
        }
        Ok(())
    }
}
