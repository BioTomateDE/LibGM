use crate::elem::GMResourceByID;
// SPDX-License-Identifier: GPL-3.0-only
use crate::elem::texture_page_item::TexturePageItem;
use crate::prelude::*;
use crate::wad::GMRef;
use crate::wad::save::writer::DataWriter;

impl DataWriter<'_> {
    /// Writes the resource ID (index) of a `GMRef`.
    ///
    /// # Parameters
    /// - `resource`: The resource reference whose index to write.
    #[inline]
    pub fn write_resource_id<T: GMResourceByID>(&mut self, resource: GMRef<T>) {
        self.write_i32(resource.as_i32());
    }

    /// Writes the resource ID (index) of a `GMRef` or `-1` if it is [`None`].
    ///
    /// # Parameters
    /// - `resource`: The resource reference whose index to write.
    #[inline]
    pub fn write_resource_id_opt<T: GMResourceByID>(&mut self, resource: Option<GMRef<T>>) {
        self.write_i32(resource.map_or(-1, GMRef::as_i32));
    }

    /// Writes a GameMaker string reference as a pointer placeholder.
    #[inline]
    pub fn write_gm_string(&mut self, string_ref: GMRef<String>) -> Result<()> {
        let elem: &String = self.gm_data.strings.by_ref(string_ref)?;
        self.write_pointer(elem);
        Ok(())
    }

    /// Writes a GameMaker string reference as a pointer placeholder or `0` if it is [`None`].
    #[inline]
    pub fn write_gm_string_opt(&mut self, string_ref_opt: Option<GMRef<String>>) -> Result<()> {
        if let Some(string_ref) = string_ref_opt {
            self.write_gm_string(string_ref)
        } else {
            self.write_i32(0);
            Ok(())
        }
    }

    /// Writes a GameMaker texture page item reference as a pointer placeholder.
    #[inline]
    pub fn write_gm_texture(&mut self, texture_ref: GMRef<TexturePageItem>) -> Result<()> {
        let elem: &TexturePageItem = self.gm_data.texture_page_items.by_ref(texture_ref)?;
        self.write_pointer(elem);
        Ok(())
    }

    /// Writes a GameMaker texture page item reference as a pointer placeholder or `0` if it is [`None`].
    #[inline]
    pub fn write_gm_texture_opt(
        &mut self,
        texture_ref_opt: Option<GMRef<TexturePageItem>>,
    ) -> Result<()> {
        if let Some(texture_ref) = texture_ref_opt {
            self.write_gm_texture(texture_ref)
        } else {
            self.write_i32(0);
            Ok(())
        }
    }
}
