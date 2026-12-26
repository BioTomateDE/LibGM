// SPDX-License-Identifier: GPL-3.0-only
//! I literally have no idea what this is.
//! I Copied this from UndertaleModTool in 2025-04-01.
//! Still no idea what YYSWF is.
//! Fuck this module.

mod collision_mask;
pub mod frame;
pub mod item;

use self::collision_mask::CollisionMask;
use self::frame::SwfFrame;
use self::item::SwfItem;
use crate::elem::GMElement;
use crate::prelude::*;
use crate::util::init::vec_with_capacity;
use crate::wad::Blob;
use crate::wad::load::reader::DataReader;
use crate::wad::save::writer::DataWriter;

#[derive(Debug, Clone, PartialEq)]
pub struct SwfData {
    pub swf_version: i32,
    pub yyswf_version: i32,
    pub jpeg_table: Blob<Vec<u8>>,
    pub timeline: SwfTimeline,
}

#[derive(Debug, Clone, PartialEq)]
pub struct SwfTimeline {
    pub framerate: i32,
    pub min_x: f32,
    pub max_x: f32,
    pub min_y: f32,
    pub max_y: f32,
    pub mask_width: i32,
    pub mask_height: i32,
    pub used_items: Vec<SwfItem>,
    pub frames: Vec<SwfFrame>,
    pub collision_masks: Vec<CollisionMask>,
}

impl GMElement for SwfTimeline {
    fn deserialize(reader: &mut DataReader) -> Result<Self> {
        let used_items: Vec<SwfItem> = reader.read_simple_list()?;
        let framerate = reader.read_i32()?;
        let frames_count = reader.read_u32()?;
        let min_x = reader.read_f32()?;
        let max_x = reader.read_f32()?;
        let min_y = reader.read_f32()?;
        let max_y = reader.read_f32()?;
        let collision_masks_count = reader.read_u32()?;
        let mask_width = reader.read_i32()?;
        let mask_height = reader.read_i32()?;

        let mut frames: Vec<SwfFrame> = vec_with_capacity(frames_count)?;
        for _ in 0..frames_count {
            frames.push(SwfFrame::deserialize(reader)?);
        }

        let mut collision_masks: Vec<CollisionMask> = vec_with_capacity(collision_masks_count)?;
        for _ in 0..collision_masks_count {
            collision_masks.push(CollisionMask::deserialize(reader)?);
        }

        Ok(Self {
            framerate,
            min_x,
            max_x,
            min_y,
            max_y,
            mask_width,
            mask_height,
            used_items,
            frames,
            collision_masks,
        })
    }

    fn serialize(&self, writer: &mut DataWriter) -> Result<()> {
        writer.write_simple_list(&self.used_items)?;
        writer.write_i32(self.framerate);
        writer.write_usize(self.frames.len())?;
        writer.write_f32(self.min_x);
        writer.write_f32(self.max_x);
        writer.write_f32(self.min_y);
        writer.write_f32(self.max_y);
        writer.write_usize(self.collision_masks.len())?;
        writer.write_i32(self.mask_width);
        writer.write_i32(self.mask_height);
        for frame in &self.frames {
            writer.write_elem(frame)?;
        }
        for mask in &self.collision_masks {
            writer.write_elem(mask)?;
        }
        Ok(())
    }
}

pub const MATRIX33_SIZE: usize = 9;

#[derive(Debug, Clone, PartialEq)]
pub struct Matrix33 {
    pub values: [f32; MATRIX33_SIZE],
}

impl GMElement for Matrix33 {
    fn deserialize(reader: &mut DataReader) -> Result<Self> {
        let mut values = [0f32; MATRIX33_SIZE];
        for item in &mut values {
            *item = reader.read_f32()?;
        }
        Ok(Self { values })
    }

    fn serialize(&self, writer: &mut DataWriter) -> Result<()> {
        for item in &self.values {
            writer.write_f32(*item);
        }
        Ok(())
    }
}

pub const COLOR_MATRIX_SIZE: usize = 4;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ColorMatrix {
    pub additive: [i32; COLOR_MATRIX_SIZE],
    pub multiply: [i32; COLOR_MATRIX_SIZE],
}

impl GMElement for ColorMatrix {
    fn deserialize(reader: &mut DataReader) -> Result<Self> {
        let mut additive = [0i32; COLOR_MATRIX_SIZE];
        for item in &mut additive {
            *item = reader.read_i32()?;
        }

        let mut multiply = [0i32; COLOR_MATRIX_SIZE];
        for item in &mut multiply {
            *item = reader.read_i32()?;
        }

        Ok(Self { additive, multiply })
    }

    fn serialize(&self, writer: &mut DataWriter) -> Result<()> {
        for item in &self.additive {
            writer.write_i32(*item);
        }
        for item in &self.multiply {
            writer.write_i32(*item);
        }
        Ok(())
    }
}
