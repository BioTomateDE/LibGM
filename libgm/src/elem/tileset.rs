// SPDX-License-Identifier: GPL-3.0-only

use crate::elem::GMComplexElement;
use crate::elem::GMElement;
use crate::elem::texture_page_item::TexturePageItem;
use crate::prelude::*;
use crate::util::init::safe_filled_vec;
use crate::util::init::vec_with_capacity;
use crate::wad::GMRef;
use crate::wad::GMVersion;
use crate::wad::chunk::gm_asset_list_chunk;
use crate::wad::load::reader::DataReader;
use crate::wad::save::writer::DataWriter;

const ALIGNMENT: u32 = 8;

/// Backgrounds / tileset entries.
///
/// For GameMaker Studio 2, these will only ever be a tileset.
/// For GameMaker Studio 1, these are usually a background,
/// but are sometimes repurposed as use for a tileset as well.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tilesets {
    pub elems: Vec<Option<Tileset>>,
    /// Semi-internal flag that tracks whether to
    /// align the pointer list to 8 when serializing.
    pub align: bool,
}

impl Default for Tilesets {
    fn default() -> Self {
        Self { elems: Vec::new(), align: true }
    }
}

gm_asset_list_chunk!(BGND, Tilesets, Tileset);

impl GMElement for Tilesets {
    fn deserialize(reader: &mut DataReader) -> Result<Self> {
        let pointers: Vec<u32> = reader.read_simple_list()?;
        let count = pointers.len() as u32;
        let align = pointers.iter().all(|&p| p % ALIGNMENT == 0);
        let mut elems: Vec<Option<Tileset>> = safe_filled_vec(None, count)?;

        for (idx, pointer) in pointers.into_iter().enumerate() {
            if pointer == 0 {
                continue;
            }

            let ctx = || format!("deserializing tileset {idx}/{count}");
            if align {
                reader.align(ALIGNMENT).ctx(ctx)?;
            }
            reader.assert_pos(pointer, "Tileset Pointer").ctx(ctx)?;
            let tileset = reader.read_elem_ctx(()).ctx(ctx)?;
            elems[idx] = Some(tileset);
        }

        Ok(Self { elems, align })
    }

    fn serialize(&self, writer: &mut DataWriter) -> Result<()> {
        let count: usize = self.elems.len();
        let ctx = || format!("building nullable pointer list of {count} backgrounds/tilesets");

        writer.write_usize(count).ctx(ctx)?;
        let pointer_list_pos: u32 = writer.pos();
        for _ in 0..count {
            writer.write_u32(0);
        }
        if i32::try_from(self.elems.len()).is_err() {
            bail!("Too many tilesets");
        }

        for (i, tileset_opt) in self.elems.iter().enumerate() {
            let Some(tileset) = tileset_opt else {
                continue;
            };
            if self.align {
                writer.align(ALIGNMENT);
            }
            let gmref = GMRef::<Tileset>::from_u32(i as u32);
            writer.patch_pointer_list(pointer_list_pos, gmref).ctx(ctx)?;
            writer.write_elem_ctx(tileset, ()).ctx(ctx)?;
        }
        Ok(())
    }
}

/// A background or tileset entry in a data file.
///
/// For GameMaker Studio 2, this will only ever be a tileset.
/// For GameMaker Studio 1, this is usually a background,
/// but is sometimes repurposed as use for a tileset as well.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tileset {
    /// The name of the background.
    pub name: GMRef<String>,
    /// Whether the background should be transparent.
    pub transparent: bool,
    /// Whether the background should get smoothed.
    pub smooth: bool,
    /// Whether to preload the background.
    pub preload: bool,
    /// The [`TexturePageItem`] this background uses.
    pub texture: GMRef<TexturePageItem>,
    /// Only set in GMS 2.0+.
    pub gms2_data: Option<GMS2Data>,
}

impl GMComplexElement for Tileset {
    type ReadContext = ();
    type WriteContext = ();

    const PRE_PADDING: u32 = ALIGNMENT;

    fn deserialize_complex(reader: &mut DataReader, _ctx: ()) -> Result<Self> {
        let name: GMRef<String> = reader.read_gm_string()?;
        let transparent = reader.read_bool32()?;
        let smooth = reader.read_bool32()?;
        let preload = reader.read_bool32()?;
        let texture: GMRef<TexturePageItem> = reader.read_gm_texture()?;
        let gms2_data: Option<GMS2Data> = reader.deserialize_if_version(GMVersion::GMS2)?;

        Ok(Self { name, transparent, smooth, preload, texture, gms2_data })
    }

    fn serialize_complex(&self, writer: &mut DataWriter, _ctx: ()) -> Result<()> {
        writer.write_gm_string(self.name)?;
        writer.write_bool32(self.transparent);
        writer.write_bool32(self.smooth);
        writer.write_bool32(self.preload);
        writer.write_gm_texture(self.texture)?;
        writer.write_if_ver(&self.gms2_data, "GMS2 data", GMVersion::GMS2)?;
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GMS2Data {
    /// The width of a tile in this tileset.
    pub tile_width: u32,

    /// The height of a tile in this tileset.
    pub tile_height: u32,

    /// GM 2024.14.1+ only.
    pub tile_separation_x: u32,

    /// GM 2024.14.1+ only.
    pub tile_separation_y: u32,

    /// The amount of extra empty pixels left and right a tile in this tileset.
    pub output_border_x: u32,

    /// The amount of extra empty pixels above and below a tile in this tileset.
    pub output_border_y: u32,

    /// The amount of columns this tileset has.
    pub tile_columns: u32,

    /// The number of frames of the tileset animation.
    pub items_per_tile_count: u32,

    /// Exported sprite index, if the background's corresponding sprite was
    /// marked to still be exported. Will be either 0 or -1 (depending on GM
    /// version) when the sprite is not exported, which makes this a bit
    /// ambiguous.
    ///
    /// In newer versions (2024.13), this seems to be used? see <https://github.com/BioTomateDE/LibGM/issues/5>
    pub exported_sprite_index: u32,

    /// The time for each frame in microseconds.
    pub frame_length: i64,

    /// All tile ids of this tileset.
    pub tile_ids: Vec<u32>,
}

impl GMElement for GMS2Data {
    fn deserialize(reader: &mut DataReader) -> Result<Self> {
        let unknown_always_two = reader.read_u32()?;
        reader.assert_int(unknown_always_two, 2, "Unknown Always Two")?;

        let tile_width = reader.read_u32()?;
        let tile_height = reader.read_u32()?;

        let mut tile_separation_x = 0;
        let mut tile_separation_y = 0;
        if reader.version >= GMVersion::GM2024_14_1 {
            tile_separation_x = reader.read_u32()?;
            tile_separation_y = reader.read_u32()?;
        }

        let output_border_x = reader.read_u32()?;
        let output_border_y = reader.read_u32()?;
        let tile_columns = reader.read_u32()?;

        let items_per_tile_count = reader.read_u32()?;
        if items_per_tile_count == 0 {
            bail!("Items per tile count cannot be zero");
        }

        let tile_count = reader.read_u32()?;
        let exported_sprite_index = reader.read_u32()?;
        let frame_length = reader.read_i64()?;

        let total_tile_count = tile_count.checked_mul(items_per_tile_count).ok_or_else(||
            format!(
                "Total Tile count multiplication overflowed: tile count {tile_count} * items per tile count {items_per_tile_count}"
            )
        )?;

        let mut tile_ids: Vec<u32> = vec_with_capacity(total_tile_count)?;
        for _ in 0..total_tile_count {
            tile_ids.push(reader.read_u32()?);
        }

        Ok(Self {
            tile_width,
            tile_height,
            tile_separation_x,
            tile_separation_y,
            output_border_x,
            output_border_y,
            tile_columns,
            items_per_tile_count,
            exported_sprite_index,
            frame_length,
            tile_ids,
        })
    }

    fn serialize(&self, writer: &mut DataWriter) -> Result<()> {
        writer.write_u32(2); // UnknownAlwaysTwo
        writer.write_u32(self.tile_width);
        writer.write_u32(self.tile_height);

        if writer.version() >= GMVersion::GM2024_14_1 {
            writer.write_u32(self.tile_separation_x);
            writer.write_u32(self.tile_separation_y);
        }

        writer.write_u32(self.output_border_x);
        writer.write_u32(self.output_border_y);
        writer.write_u32(self.tile_columns);

        let total_tile_count: usize = self.tile_ids.len();
        let items_per_tile = self.items_per_tile_count as usize;

        if !total_tile_count.is_multiple_of(items_per_tile) {
            bail!(
                "Background Tiles do not add up: {} total tiles, {} items per tile leaves a \
                 remainder of {}",
                total_tile_count,
                items_per_tile,
                total_tile_count % items_per_tile,
            );
        }

        let tile_count: usize = total_tile_count / items_per_tile;
        writer.write_usize(items_per_tile)?;
        writer.write_usize(tile_count)?;

        writer.write_u32(0); // UnknownAlwaysZero
        writer.write_i64(self.frame_length);
        for tile_id in &self.tile_ids {
            writer.write_u32(*tile_id);
        }
        Ok(())
    }
}
