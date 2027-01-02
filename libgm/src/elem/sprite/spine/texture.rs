// SPDX-License-Identifier: GPL-3.0-only

use crate::elem::GMElement;
use crate::prelude::*;
use crate::wad::Blob;
use crate::wad::load::reader::DataReader;
use crate::wad::save::writer::DataWriter;
use crate::wad::version::GMVersion;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SpineTexture {
    pub page_width: u32,
    pub page_height: u32,
    pub data: SpineTextureData,
}

impl GMElement for SpineTexture {
    fn deserialize(reader: &mut DataReader) -> Result<Self> {
        let page_width = reader.read_u32()?;
        let page_height = reader.read_u32()?;
        let data = if reader.version >= GMVersion::GM2023_1 {
            let texture_entry_length = reader.read_u32()?;
            SpineTextureData::Post2023_1(texture_entry_length)
        } else {
            let size = reader.read_u32()?;
            let texture_blob: Vec<u8> = reader.read_bytes_dyn(size)?.to_vec();
            SpineTextureData::Pre2023_1(Blob(texture_blob))
        };
        Ok(Self { page_width, page_height, data })
    }

    fn serialize(&self, writer: &mut DataWriter) -> Result<()> {
        writer.write_u32(self.page_width);
        writer.write_u32(self.page_height);
        if writer.version() >= GMVersion::GM2023_1 {
            if let SpineTextureData::Post2023_1(texture_entry_length) = self.data {
                writer.write_u32(texture_entry_length);
            } else {
                bail!(
                    "Expected Post2023_1 Spine Texture Entry data but got Pre2023_1 for some \
                     reason"
                );
            }
        } else if let SpineTextureData::Pre2023_1(ref texture_blob) = self.data {
            writer.write_usize(texture_blob.len())?;
            writer.write_bytes(texture_blob);
        } else {
            bail!("Expected Pre2023_1 Spine Texture Entry data but got Post2023_1 for some reason");
        }
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SpineTextureData {
    /// Texture blob raw data.
    Pre2023_1(Blob<Vec<u8>>),

    /// Texture entry count.
    Post2023_1(u32),
}
