// SPDX-License-Identifier: GPL-3.0-only
mod shuffle_textures;

use clap::ValueEnum;
use libgm::actions::toggle_debug;
use libgm::elem::texture_page::ImageFormat;
use libgm::prelude::*;

#[derive(ValueEnum, Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    EnableDebug,
    DisableDebug,
    DeserializeTextures,
    SerializeTexturesPng,
    SerializeTexturesQoi,
    SerializeTexturesBz2Qoi,
    OptimizeMemory,
    ShuffleTextures,
    Most,
}

impl Action {
    pub fn perform(self, data: &mut GMData) -> Result<()> {
        match self {
            Self::EnableDebug => toggle_debug(data, true)?,
            Self::DisableDebug => toggle_debug(data, false)?,
            Self::DeserializeTextures => data.deserialize_all_textures()?,
            Self::SerializeTexturesPng => serialize_textures(data, ImageFormat::Png)?,
            Self::SerializeTexturesQoi => serialize_textures(data, ImageFormat::Qoi)?,
            Self::SerializeTexturesBz2Qoi => serialize_textures(data, ImageFormat::Bz2Qoi)?,
            Self::OptimizeMemory => data.optimize_memory(),
            Self::ShuffleTextures => shuffle_textures::shuffle_textures(data),
            Self::Most => data.post_deserialize()?,
        }
        Ok(())
    }
}

fn serialize_textures(data: &mut GMData, format: ImageFormat) -> Result<()> {
    for texture_page in data.texture_pages.elements_mut() {
        let Some(image) = &mut texture_page.image else {
            continue;
        };
        image.change_format(format)?;
    }
    Ok(())
}
