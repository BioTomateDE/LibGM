// SPDX-License-Identifier: GPL-3.0-only
mod constant;
mod flags;
mod new;
mod old;

pub use self::constant::OptionConstant;
pub use self::flags::OptionFlags;
use crate::elem::GMElement;
use crate::elem::texture_page_item::TexturePageItem;
use crate::prelude::*;
use crate::wad::GMRef;
use crate::wad::chunk::ChunkName;
use crate::wad::load::reader::DataReader;
use crate::wad::save::writer::DataWriter;
use crate::wad::version::GMVersion;

/// Most (if not all) of these options are probably unused and remnant from GM8.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Options {
    pub flags: OptionFlags,

    /// Either 0, 1 or -1 depending on the version.
    /// Seems to be unused.
    pub window_scale: i32,
    pub window_color: u32,
    pub color_depth: u32,
    pub resolution: u32,
    pub frequency: u32,
    pub vertex_sync: i32,
    pub priority: i32,
    pub back_image: Option<GMRef<TexturePageItem>>,
    pub front_image: Option<GMRef<TexturePageItem>>,
    pub load_image: Option<GMRef<TexturePageItem>>,
    pub load_alpha: u32,
    pub constants: Vec<OptionConstant>,
}

impl GMChunk for Options {
    const NAME: ChunkName = ChunkName::OPTN;
}

impl GMElement for Options {
    fn deserialize(reader: &mut DataReader) -> Result<Self> {
        if reader.version >= GMVersion::Wad14 {
            new::deserialize(reader)
        } else {
            old::deserialize(reader)
        }
    }

    fn serialize(&self, writer: &mut DataWriter) -> Result<()> {
        if writer.version() >= GMVersion::Wad14 {
            new::serialize(writer, self)
        } else {
            old::serialize(writer, self)
        }
    }
}
