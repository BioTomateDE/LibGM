// SPDX-License-Identifier: GPL-3.0-only
mod audio;
mod bool;
mod broadcast;
pub mod color;
mod graphic;
mod instance;
mod moment;
mod particle;
mod sequence;
mod sprite_frames;
mod string;
mod text;

pub use audio::KAudio;
pub use bool::KBool;
pub use broadcast::KBroadcastMessage;
pub use color::Color;
pub use graphic::KGraphic;
pub use instance::KInstance;
pub use moment::Moment;
pub use particle::KParticle;
pub use sequence::KSequence;
pub use sprite_frames::KSpriteFrames;
pub use string::KString;
pub use text::KText;

use crate::elem::GMElement;
use crate::prelude::*;
use crate::wad::load::reader::DataReader;
use crate::wad::save::writer::DataWriter;

#[derive(Debug, Clone, PartialEq)]
pub enum Keyframes {
    Audio(KData<KAudio>),
    Instance(KData<KInstance>),
    Graphic(KData<KGraphic>),
    Sequence(KData<KSequence>),
    SpriteFrames(KData<KSpriteFrames>),
    Bool(KData<KBool>),
    // Asset(Data<Asset>),
    String(KData<KString>),
    // Int(Data<Int>),
    Color(color::ColorKData),
    Real(color::ColorKData),
    Text(KData<KText>),
    Particle(KData<KParticle>),
    BroadcastMessage(KData<KBroadcastMessage>),
}

#[derive(Debug, Clone, PartialEq)]
#[expect(private_bounds)]
pub struct KData<T: GMElement> {
    pub keyframes: Vec<Keyframe<T>>,
}

impl<T: GMElement> GMElement for KData<T> {
    fn deserialize(reader: &mut DataReader) -> Result<Self> {
        reader.align(4)?;
        let keyframes: Vec<Keyframe<T>> = reader.read_simple_list()?;
        Ok(Self { keyframes })
    }

    fn serialize(&self, writer: &mut DataWriter) -> Result<()> {
        writer.align(4);
        writer.write_simple_list(&self.keyframes)?;
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq)]
#[expect(private_bounds)]
pub struct Keyframe<T: GMElement> {
    pub key: f32,
    pub length: f32,
    pub stretch: bool,
    pub disabled: bool,
    pub channels: Vec<TrackChannel<T>>,
}

impl<T: GMElement> GMElement for Keyframe<T> {
    fn deserialize(reader: &mut DataReader) -> Result<Self> {
        let key = reader.read_f32()?;
        let length = reader.read_f32()?;
        let stretch = reader.read_bool32()?;
        let disabled = reader.read_bool32()?;
        let channels: Vec<TrackChannel<T>> = reader.read_simple_list()?;
        Ok(Self { key, length, stretch, disabled, channels })
    }

    fn serialize(&self, writer: &mut DataWriter) -> Result<()> {
        writer.write_f32(self.key);
        writer.write_f32(self.length);
        writer.write_bool32(self.stretch);
        writer.write_bool32(self.disabled);
        writer.write_simple_list(&self.channels)?;
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[expect(private_bounds)]
pub struct TrackChannel<T: GMElement> {
    pub id: i32,
    pub value: T,
}

impl<T: GMElement> GMElement for TrackChannel<T> {
    fn deserialize(reader: &mut DataReader) -> Result<Self> {
        let id: i32 = reader.read_i32()?;
        let value: T = reader.read_elem()?;
        Ok(Self { id, value })
    }

    fn serialize(&self, writer: &mut DataWriter) -> Result<()> {
        writer.write_i32(self.id);
        writer.write_elem(&self.value)?;
        Ok(())
    }
}
