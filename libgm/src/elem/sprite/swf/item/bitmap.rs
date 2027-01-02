// SPDX-License-Identifier: GPL-3.0-only
use crate::elem::GMElement;
use crate::gm_enum::gm_enum;
use crate::prelude::*;
use crate::wad::Blob;
use crate::wad::load::reader::DataReader;
use crate::wad::save::writer::DataWriter;
use crate::wad::version::GMVersion;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BitmapData {
    pub bitmap_type: BitmapType,
    pub width: i32,
    pub height: i32,
    pub ver_data: BitmapVersionData,
}

gm_enum!(BitmapType {
    JpegNoHeader = 0,
    Jpeg = 1,
    JpegWithAlpha = 2,
    Png = 3,
    Gif = 4,
    Lossless8Bit = 5,
    Lossless15Bit = 6,
    Lossless24Bit = 7,
    Lossless8BitAlpha = 8,
    Lossless32Bit = 9,
});

impl GMElement for BitmapData {
    fn deserialize(reader: &mut DataReader) -> Result<Self> {
        let bitmap_type: BitmapType = reader.read_enum()?;
        let width = reader.read_i32()?;
        let height = reader.read_i32()?;

        let ver_data = if reader.version >= GMVersion::GM2022_1 {
            let tpe_index = reader.read_i32()?;
            BitmapVersionData::Post2022_1(VersionDataPost2022_1 { tpe_index })
        } else {
            let image_data_length = reader.read_count("YYSWF Bitmap Image Data")?;
            let alpha_data_length = reader.read_count("YYSWF Bitmap Alpha Data")?;
            let color_palette_data_length = reader.read_count("YYSWF Bitmap Color Palette Data")?;

            let image_data: Vec<u8> = reader
                .read_bytes_dyn(image_data_length)
                .ctx("reading Image Data of Bitmap Data")?
                .to_vec();
            let alpha_data: Vec<u8> = reader
                .read_bytes_dyn(alpha_data_length)
                .ctx("reading Alpha Data of Bitmap Data")?
                .to_vec();
            let color_palette_data: Vec<u8> = reader
                .read_bytes_dyn(color_palette_data_length)
                .ctx("reading Color Palette Data of Bitmap Data")?
                .to_vec();

            reader.align(4)?;
            BitmapVersionData::Pre2022_1(VersionDataPre2022_1 {
                image_data: Blob(image_data),
                alpha_data: Blob(alpha_data),
                color_palette_data: Blob(color_palette_data),
            })
        };

        Ok(Self { bitmap_type, width, height, ver_data })
    }

    fn serialize(&self, writer: &mut DataWriter) -> Result<()> {
        writer.write_enum(self.bitmap_type);
        writer.write_i32(self.width);
        writer.write_i32(self.height);
        if writer.version() >= GMVersion::GM2022_1 {
            if let BitmapVersionData::Post2022_1(ref data) = self.ver_data {
                writer.write_i32(data.tpe_index);
            } else {
                bail!("Sprite YYSWF Bitmap Data: TPE Index not set in Post 2022.1+");
            }
        } else if let BitmapVersionData::Pre2022_1(ref data) = self.ver_data {
            writer.write_usize(data.image_data.len())?;
            writer.write_usize(data.alpha_data.len())?;
            writer.write_usize(data.color_palette_data.len())?;
            writer.write_bytes(&data.image_data);
            writer.write_bytes(&data.alpha_data);
            writer.write_bytes(&data.color_palette_data);
            writer.align(4);
        } else {
            bail!("Sprite YYSWF Bitmap Data: version specific data not set in Pre 2022.1+");
        }
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BitmapVersionData {
    Pre2022_1(VersionDataPre2022_1),
    Post2022_1(VersionDataPost2022_1),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VersionDataPre2022_1 {
    pub image_data: Blob<Vec<u8>>,
    pub alpha_data: Blob<Vec<u8>>,
    pub color_palette_data: Blob<Vec<u8>>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VersionDataPost2022_1 {
    pub tpe_index: i32,
}
