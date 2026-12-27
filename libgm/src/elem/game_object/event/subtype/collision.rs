// SPDX-License-Identifier: GPL-3.0-only
use crate::elem::game_object::GameObject;
use crate::elem::game_object::event::EventSubtype;
use crate::prelude::*;

/// Triggered when this game object instance collides
/// with another game object (any instance).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct Collision {
    /// The other game object to check collision against.
    ///
    /// This becomes the [`InstanceType::Other`] context.
    ///
    /// [`InstanceType::Other`]: crate::gml::instruction::InstanceType::Other
    pub object: GMRef<GameObject>,
}

impl EventSubtype for Collision {
    fn decode(object_id: i32) -> Result<Self> {
        if let Some(gmref) = GMRef::try_from_i32(object_id) {
            Ok(Self::new(gmref))
        } else {
            // TODO: should this be supported via `Option<GMRef<GameObject>>`?
            bail!("Object ID is -1")
        }
    }

    fn encode(self) -> i32 {
        self.object.as_i32()
    }
}

impl Collision {
    /// Creates a new [`Collision`] with the given game object reference.
    #[must_use]
    pub const fn new(game_object_ref: GMRef<GameObject>) -> Self {
        Self { object: game_object_ref }
    }
}
