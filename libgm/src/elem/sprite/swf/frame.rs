// SPDX-License-Identifier: GPL-3.0-only
use crate::elem::GMElement;
use crate::elem::sprite::swf::ColorMatrix;
use crate::elem::sprite::swf::Matrix33;
use crate::prelude::*;
use crate::util::init::vec_with_capacity;
use crate::wad::load::reader::DataReader;
use crate::wad::save::writer::DataWriter;

#[derive(Debug, Clone, PartialEq)]
pub struct SwfFrame {
    pub frame_objects: Vec<SwfObject>,
    pub min_x: f32,
    pub max_x: f32,
    pub min_y: f32,
    pub max_y: f32,
}

impl GMElement for SwfFrame {
    fn deserialize(reader: &mut DataReader) -> Result<Self> {
        let frame_object_count = reader.read_u32()?;
        let min_x = reader.read_f32()?;
        let max_x = reader.read_f32()?;
        let min_y = reader.read_f32()?;
        let max_y = reader.read_f32()?;
        let mut frame_objects: Vec<SwfObject> = vec_with_capacity(frame_object_count)?;
        for _ in 0..frame_object_count {
            frame_objects.push(SwfObject::deserialize(reader)?);
        }
        Ok(Self { frame_objects, min_x, max_x, min_y, max_y })
    }

    fn serialize(&self, writer: &mut DataWriter) -> Result<()> {
        writer.write_usize(self.frame_objects.len())?;
        writer.write_f32(self.min_x);
        writer.write_f32(self.max_x);
        writer.write_f32(self.min_y);
        writer.write_f32(self.max_y);
        for frame_object in &self.frame_objects {
            writer.write_elem(frame_object)?;
        }
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct SwfObject {
    pub char_id: i32,
    pub char_index: i32,
    pub depth: i32,
    pub clipping_depth: i32,
    pub transformation_matrix: Matrix33,
    pub color_matrix: ColorMatrix,
    pub min_x: f32,
    pub max_x: f32,
    pub min_y: f32,
    pub max_y: f32,
}

impl GMElement for SwfObject {
    fn deserialize(reader: &mut DataReader) -> Result<Self> {
        let char_id = reader.read_i32()?;
        let char_index = reader.read_i32()?;
        let depth = reader.read_i32()?;
        let clipping_depth = reader.read_i32()?;
        let color_matrix = ColorMatrix::deserialize(reader)?;
        let min_x = reader.read_f32()?;
        let max_x = reader.read_f32()?;
        let min_y = reader.read_f32()?;
        let max_y = reader.read_f32()?;
        let transformation_matrix = Matrix33::deserialize(reader)?;

        Ok(Self {
            char_id,
            char_index,
            depth,
            clipping_depth,
            transformation_matrix,
            color_matrix,
            min_x,
            max_x,
            min_y,
            max_y,
        })
    }

    fn serialize(&self, writer: &mut DataWriter) -> Result<()> {
        writer.write_i32(self.char_id);
        writer.write_i32(self.char_index);
        writer.write_i32(self.depth);
        writer.write_i32(self.clipping_depth);
        writer.write_elem(&self.color_matrix)?;
        writer.write_f32(self.min_x);
        writer.write_f32(self.max_x);
        writer.write_f32(self.min_y);
        writer.write_f32(self.max_y);
        writer.write_elem(&self.transformation_matrix)?;
        Ok(())
    }
}
