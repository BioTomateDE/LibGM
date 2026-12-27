// SPDX-License-Identifier: GPL-3.0-only
use crate::elem::GMElement;
use crate::elem::game_object::GameObject;
use crate::elem::room::InstanceID;
use crate::gml::Code;
use crate::prelude::*;
use crate::wad::GMRef;
use crate::wad::GMVersion;
use crate::wad::load::reader::DataReader;
use crate::wad::save::writer::DataWriter;

#[derive(Debug, Clone, PartialEq)]
pub struct RoomGameObject {
    pub x: i32,
    pub y: i32,
    pub object_definition: GMRef<GameObject>,
    pub instance_id: InstanceID,
    pub creation_code: GMRef<Code>,
    pub scale_x: f32,
    pub scale_y: f32,
    pub image_speed: Option<f32>,
    pub image_index: Option<u32>,
    pub color: u32,
    pub rotation: f32,
    /// Set in WAD16+
    pub pre_create_code: Option<GMRef<Code>>,
}

impl GMElement for RoomGameObject {
    fn deserialize(reader: &mut DataReader) -> Result<Self> {
        let x = reader.read_i32()?;
        let y = reader.read_i32()?;
        let object_definition: GMRef<GameObject> = reader.read_resource_by_id()?;
        let instance_id = InstanceID(reader.read_i32()?);
        let creation_code: GMRef<Code> = reader.read_resource_by_id()?;
        let scale_x = reader.read_f32()?;
        let scale_y = reader.read_f32()?;
        let mut image_speed: Option<f32> = None;
        let mut image_index: Option<u32> = None;
        if reader.version >= GMVersion::GMS2_2_2_302 {
            image_speed = Some(reader.read_f32()?);
            image_index = Some(reader.read_u32()?);
        }
        let color = reader.read_u32()?;
        let rotation = reader.read_f32()?; // {~~} FloatAsInt (negative zero handling stuff)

        // TODO: is that dependent on WAD or something else?
        let pre_create_code = if reader.version >= GMVersion::Wad16 {
            Some(reader.read_resource_by_id()?)
        } else {
            None
        };

        Ok(Self {
            x,
            y,
            object_definition,
            instance_id,
            creation_code,
            scale_x,
            scale_y,
            image_speed,
            image_index,
            color,
            rotation,
            pre_create_code,
        })
    }

    fn serialize(&self, writer: &mut DataWriter) -> Result<()> {
        writer.write_i32(self.x);
        writer.write_i32(self.y);
        writer.write_resource_id(self.object_definition);
        writer.write_i32(self.instance_id.0);
        writer.write_resource_id(self.creation_code);
        writer.write_f32(self.scale_x);
        writer.write_f32(self.scale_y);
        writer.write_if_ver(&self.image_speed, "Image Speed", GMVersion::GMS2_2_2_302)?;
        writer.write_if_ver(&self.image_index, "Image Index", GMVersion::GMS2_2_2_302)?;
        writer.write_u32(self.color);
        writer.write_f32(self.rotation);
        if writer.version() >= GMVersion::Wad16 {
            let code = self.pre_create_code.ok_or("Pre-Create code not set in WAD16+")?;
            writer.write_resource_id(code);
        }
        Ok(())
    }
}
