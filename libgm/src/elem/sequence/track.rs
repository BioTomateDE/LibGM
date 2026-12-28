// SPDX-License-Identifier: GPL-3.0-only
pub mod keyframe;

use self::keyframe::Keyframes;
use crate::elem::GMElement;
use crate::elem::animation_curve::AnimationCurve;
use crate::gm_enum::gm_enum;
use crate::prelude::*;
use crate::util::init::vec_with_capacity;
use crate::wad::load::reader::DataReader;
use crate::wad::save::writer::DataWriter;

#[derive(Debug, Clone, PartialEq)]
pub struct Track {
    /// Name for the type/model of track, such as `GMGroupTrack`,
    /// `GMInstanceTrack`, `GMRealTrack`, etc.
    pub model_name: GMRef<String>,

    /// Name of the track. Can be user-assigned or the name of a property or
    /// asset.
    pub name: GMRef<String>,

    /// Builtin name for the track, representing the type of property, or 0 if
    /// not applicable.
    pub builtin_name: BuiltinName,

    /// Traits for the track.
    pub flags: Flags,

    /// Whether the track is a creation track (whatever that means).
    pub is_creation_track: bool,

    /// Tags for the track (which might not be used?).
    pub tags: Vec<i32>,

    /// List of sub-tracks of this track.
    pub sub_tracks: Vec<Self>,

    /// Keyframe store of this track.
    pub keyframes: Keyframes,

    /// Owned resources of this track (such as animation curves).
    pub owned_resources: Vec<AnimationCurve>,

    /// `"GMAnimCurve"`. None when `owned_resources.is_empty()`.
    // This is kind of a hack
    pub animcurve_string: Option<GMRef<String>>,
}

impl GMElement for Track {
    fn deserialize(reader: &mut DataReader) -> Result<Self> {
        let model_name_str: &str = reader.force_read_string()?;
        reader.cur_pos -= 4;
        let model_name: GMRef<String> = reader.read_gm_string()?;

        let name: GMRef<String> = reader.read_gm_string()?;
        let builtin_name: BuiltinName = reader.read_enum()?;
        let flags = reader.read_i32()?;
        let flags =
            Flags::from_bits(flags).ok_or_else(|| format!("Invalid Track Flags {flags:08X}"))?;
        let is_creation_track = reader.read_bool32()?;

        let tag_count = reader.read_count("Track Tag")?;
        let owned_resources_count = reader.read_count("Track Owned Resource")?;
        let track_count = reader.read_count("Track")?;

        let mut tags: Vec<i32> = vec_with_capacity(tag_count)?;
        for _ in 0..tag_count {
            tags.push(reader.read_i32()?);
        }

        let mut owned_resources: Vec<AnimationCurve> = vec_with_capacity(owned_resources_count)?;
        let mut animcurve_string = None;

        for _ in 0..owned_resources_count {
            let string: &str = reader.force_read_string()?;
            reader.cur_pos -= 4;
            animcurve_string = Some(reader.read_gm_string()?);
            if string != "GMAnimCurve" {
                bail!(
                    "Expected owned resource thingy of Track to be \"GMAnimCurve\"; \
                    but found {animcurve_string:?} for Track {name:?}"
                );
            }
            owned_resources.push(AnimationCurve::deserialize(reader)?);
        }

        let mut sub_tracks: Vec<Self> = vec_with_capacity(track_count)?;
        for _ in 0..track_count {
            sub_tracks.push(Self::deserialize(reader)?);
        }

        let keyframes = match model_name_str {
            "GMAudioTrack" => Keyframes::Audio(keyframe::KData::deserialize(reader)?),
            "GMInstanceTrack" => Keyframes::Instance(keyframe::KData::deserialize(reader)?),
            "GMGraphicTrack" => Keyframes::Graphic(keyframe::KData::deserialize(reader)?),
            "GMSequenceTrack" => Keyframes::Sequence(keyframe::KData::deserialize(reader)?),
            "GMSpriteFramesTrack" => Keyframes::SpriteFrames(keyframe::KData::deserialize(reader)?),
            "GMAssetTrack" => bail!("Asset Track not yet supported"),
            "GMBoolTrack" => Keyframes::Bool(keyframe::KData::deserialize(reader)?),
            "GMStringTrack" => Keyframes::String(keyframe::KData::deserialize(reader)?),
            "GMIntTrack" => bail!("Int Track not yet supported"),
            "GMColourTrack" => Keyframes::Color(keyframe::color::ColorKData::deserialize(reader)?),
            "GMRealTrack" => Keyframes::Real(keyframe::color::ColorKData::deserialize(reader)?),
            "GMTextTrack" => Keyframes::Text(keyframe::KData::deserialize(reader)?),
            "GMParticleTrack" => Keyframes::Particle(keyframe::KData::deserialize(reader)?),
            _ => bail!("Invalid Track Model Name {model_name:?}"),
        };

        Ok(Self {
            model_name,
            name,
            builtin_name,
            flags,
            is_creation_track,
            tags,
            sub_tracks,
            keyframes,
            owned_resources,
            animcurve_string,
        })
    }

    fn serialize(&self, writer: &mut DataWriter) -> Result<()> {
        writer.write_gm_string(self.model_name)?;
        writer.write_gm_string(self.name)?;
        writer.write_enum(self.builtin_name);
        writer.write_i32(self.flags.bits());
        writer.write_bool32(self.is_creation_track);
        writer.write_usize(self.tags.len())?;
        writer.write_usize(self.owned_resources.len())?;
        writer.write_usize(self.sub_tracks.len())?;
        for tag in &self.tags {
            writer.write_i32(*tag);
        }
        for animation_curve in &self.owned_resources {
            // this can be null if there were no owned resources when deserializing but resources were added afterward
            let animcurve_str = self.animcurve_string.ok_or("Animcurve string is not set")?;
            writer.write_gm_string(animcurve_str)?;
            writer.write_elem(animation_curve)?;
        }
        for track in &self.sub_tracks {
            writer.write_elem(track)?;
        }
        match &self.keyframes {
            Keyframes::Audio(k) => writer.write_elem(k)?,
            Keyframes::Instance(k) => writer.write_elem(k)?,
            Keyframes::Graphic(k) => writer.write_elem(k)?,
            Keyframes::Sequence(k) => writer.write_elem(k)?,
            Keyframes::SpriteFrames(k) => writer.write_elem(k)?,
            Keyframes::Bool(k) => writer.write_elem(k)?,
            Keyframes::String(k) => writer.write_elem(k)?,
            Keyframes::Color(k) | Keyframes::Real(k) => writer.write_elem(k)?,
            Keyframes::Text(k) => writer.write_elem(k)?,
            Keyframes::Particle(k) => writer.write_elem(k)?,
            Keyframes::BroadcastMessage(k) => writer.write_elem(k)?,
        }
        Ok(())
    }
}

gm_enum!( BuiltinName {
    /// No idea when/why this happens exactly
    None = 0,
    Gain = 5,
    Pitch = 6,
    Falloff = 7,
    RotationOrImageAngle = 8,
    BlendAdd = 9,
    BlendMultiplyOrImageBlend = 10,
    Mask = 12,
    Subject = 13,
    Position = 14,
    Scale = 15,
    Origin = 16,
    ImageSpeed = 17,
    ImageIndex = 18,
    FrameSize = 20,
    CharacterSpacing = 21,
    LineSpacing = 22,
    ParagraphSpacing = 23,
});

bitflags::bitflags! {
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
    pub struct Flags: i32 {
        const CHILDREN_IGNORE_ORIGIN = 0x1;
    }
}
