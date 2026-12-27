// SPDX-License-Identifier: GPL-3.0-only
use crate::elem::animation_curve::AnimationCurve;
use crate::elem::font::Font;
use crate::elem::function::Function;
use crate::elem::game_object::GameObject;
use crate::elem::particle_system::ParticleSystem;
use crate::elem::path::Path;
use crate::elem::room::InstanceID;
use crate::elem::room::Room;
use crate::elem::script::Script;
use crate::elem::sequence::Sequence;
use crate::elem::shader::Shader;
use crate::elem::sound::Sound;
use crate::elem::sprite::Sprite;
use crate::elem::tileset::Tileset;
use crate::elem::timeline::Timeline;
use crate::prelude::*;

/// A modern (2023.something) reference to game assets.
/// Used with the [`PushReference`] (`pushref`) instruction.
///
/// [`PushReference`]: crate::gml::Instruction::PushReference
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AssetReference {
    Object(GMRef<GameObject>),
    Sprite(GMRef<Sprite>),
    Sound(GMRef<Sound>),
    Room(GMRef<Room>),
    Path(GMRef<Path>),
    Script(GMRef<Script>),
    Font(GMRef<Font>),
    Timeline(GMRef<Timeline>),
    Shader(GMRef<Shader>),
    Sequence(GMRef<Sequence>),
    AnimationCurve(GMRef<AnimationCurve>),
    ParticleSystem(GMRef<ParticleSystem>),
    Tileset(GMRef<Tileset>),
    Instance(InstanceID),
    /// Weird special reference since functions use reference chains.
    /// Functions therefore do not have an actual asset type byte.
    Function(GMRef<Function>),
}

impl AssetReference {
    /// Constructs a new asset reference based on the normalized serialized
    /// form.
    ///
    /// This uses the 2024.4+ format.
    ///
    /// Note that function references have to be constructed separately.
    pub fn decode(raw: u32) -> Result<Self> {
        let ty = (raw >> 24) as u8;
        let id = raw as i32 & 0xFF_FFFF;
        Ok(match ty {
            0 => Self::Object(GMRef::from_i32(id)),
            1 => Self::Sprite(GMRef::from_i32(id)),
            2 => Self::Sound(GMRef::from_i32(id)),
            3 => Self::Room(GMRef::from_i32(id)),
            4 => Self::Path(GMRef::from_i32(id)),
            5 => Self::Script(GMRef::from_i32(id)),
            6 => Self::Font(GMRef::from_i32(id)),
            7 => Self::Timeline(GMRef::from_i32(id)),
            8 => Self::Shader(GMRef::from_i32(id)),
            9 => Self::Sequence(GMRef::from_i32(id)),
            10 => Self::AnimationCurve(GMRef::from_i32(id)),
            11 => Self::ParticleSystem(GMRef::from_i32(id)),
            13 => Self::Tileset(GMRef::from_i32(id)),
            14 => Self::Instance(InstanceID(id)),
            _ => bail!("Invalid asset type {ty}"),
        })
    }

    /// Constructs a new asset reference based on the old (pre-2024.4)
    /// serialized form.
    ///
    /// Note that function references have to be constructed separately.
    pub fn decode_old(raw: u32) -> Result<Self> {
        let ty = (raw >> 24) as u8;
        let id = raw as i32 & 0xFF_FFFF;
        Ok(match ty {
            0 => Self::Object(GMRef::from_i32(id)),
            1 => Self::Sprite(GMRef::from_i32(id)),
            2 => Self::Sound(GMRef::from_i32(id)),
            3 => Self::Room(GMRef::from_i32(id)),
            4 => Self::Tileset(GMRef::from_i32(id)),
            5 => Self::Path(GMRef::from_i32(id)),
            6 => Self::Script(GMRef::from_i32(id)),
            7 => Self::Font(GMRef::from_i32(id)),
            8 => Self::Timeline(GMRef::from_i32(id)),
            10 => Self::Shader(GMRef::from_i32(id)),
            11 => Self::Sequence(GMRef::from_i32(id)),
            12 => Self::AnimationCurve(GMRef::from_i32(id)),
            13 => Self::ParticleSystem(GMRef::from_i32(id)),
            14 => Self::Instance(InstanceID(id)),
            _ => bail!("Invalid asset type {ty}"),
        })
    }

    /// The normalized asset type of this asset reference, expressed as a
    /// number.
    ///
    /// This uses the 2024.4+ asset type.
    ///
    /// NOTE: Functions return the `Script` asset type since they don't
    /// "actually have one".
    #[must_use]
    pub const fn asset_type(self) -> u8 {
        match self {
            Self::Object(_) => 0,
            Self::Sprite(_) => 1,
            Self::Sound(_) => 2,
            Self::Room(_) => 3,
            Self::Path(_) => 4,
            Self::Script(_) | Self::Function(_) => 5,
            Self::Font(_) => 6,
            Self::Timeline(_) => 7,
            Self::Shader(_) => 8,
            Self::Sequence(_) => 9,
            Self::AnimationCurve(_) => 10,
            Self::ParticleSystem(_) => 11,
            Self::Tileset(_) => 13,
            Self::Instance(_) => 14,
        }
    }

    /// The old (pre-2024.4) asset type of this asset reference, expressed as a
    /// number.
    ///
    /// NOTE: Functions return the `Script` asset type since they don't
    /// "actually have one".
    #[must_use]
    pub const fn asset_type_old(self) -> u8 {
        match self {
            Self::Object(_) => 0,
            Self::Sprite(_) => 1,
            Self::Sound(_) => 2,
            Self::Room(_) => 3,
            Self::Tileset(_) => 4,
            Self::Path(_) => 5,
            Self::Script(_) | Self::Function(_) => 6,
            Self::Font(_) => 7,
            Self::Timeline(_) => 8,
            Self::Shader(_) => 10,
            Self::Sequence(_) => 11,
            Self::AnimationCurve(_) => 12,
            Self::ParticleSystem(_) => 13,
            Self::Instance(_) => 14,
        }
    }

    /// The u24 asset id (aka index) of this asset reference.
    #[must_use]
    pub const fn asset_id(self) -> u32 {
        match self {
            Self::Object(gm_ref) => gm_ref.as_u32(),
            Self::Sprite(gm_ref) => gm_ref.as_u32(),
            Self::Sound(gm_ref) => gm_ref.as_u32(),
            Self::Room(gm_ref) => gm_ref.as_u32(),
            Self::Tileset(gm_ref) => gm_ref.as_u32(),
            Self::Path(gm_ref) => gm_ref.as_u32(),
            Self::Script(gm_ref) => gm_ref.as_u32(),
            Self::Font(gm_ref) => gm_ref.as_u32(),
            Self::Timeline(gm_ref) => gm_ref.as_u32(),
            Self::Shader(gm_ref) => gm_ref.as_u32(),
            Self::Sequence(gm_ref) => gm_ref.as_u32(),
            Self::AnimationCurve(gm_ref) => gm_ref.as_u32(),
            Self::ParticleSystem(gm_ref) => gm_ref.as_u32(),
            Self::Instance(inst) => inst.0 as u32,
            Self::Function(gm_ref) => gm_ref.as_u32(),
        }
    }

    /// The normalized (2024.4+) serialized form of this asset reference.
    #[must_use]
    pub const fn encode(self) -> u32 {
        let id = self.asset_id() & 0xFF_FFFF;
        let ty = self.asset_type() as u32;
        id & (ty << 24)
    }

    /// The old (pre-2024.4) serialized form of this asset reference.
    #[must_use]
    pub const fn encode_old(self) -> u32 {
        let id = self.asset_id() & 0xFF_FFFF;
        let ty = self.asset_type_old() as u32;
        id & (ty << 24)
    }
}
