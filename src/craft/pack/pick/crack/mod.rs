//! Cracks: the rock or the ore node the robot keeps striking cracks in three stages before it
//! breaks. Softer stone and a pick above what the stone needs take fewer blows, and three seconds
//! without a blow and the crack is forgotten. On the face of the ground the crack shows the share of
//! the work of the pit done, see [`Crack::mark`], and the work itself is kept. [`face`] judges the
//! blows on the ground, [`look`] draws the crack where the blows land.

mod face;
mod look;
mod material;

#[cfg(test)]
mod tests;

pub(crate) use face::face;
pub(crate) use look::plugin;

use bevy::math::DVec3;
use bevy::prelude::*;

use super::tune::{CRACK_IDLE, FACE_SPAN, MOHS_PER_BLOW, MOST_BLOWS, SOIL_MOHS};
use crate::audio::Outer;
use crate::craft::matter::Mineral;
use crate::world::rocks::RockId;

/// What a crack is in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Spot {
    /// A rock or a mineral node of a cave.
    Rock(RockId),
    /// A face of the ground, told apart by where it is struck.
    Face,
}

/// The crack the robot works on, if any.
#[derive(Resource, Debug, Clone, Copy, PartialEq, Default)]
pub struct Crack {
    /// What is cracked.
    pub on: Option<Spot>,
    /// Where the first blow of the crack landed, in the frame of the anchor.
    pub at: DVec3,
    /// Blows taken so far.
    pub blows: u8,
    /// Blows it takes to break.
    pub need: u8,
    /// Seconds since the last blow.
    pub idle: f32,
}

impl Crack {
    /// Strikes `spot` at `at`, in the frame of the anchor, with a blow of the `need` it takes to
    /// break; the crack stays where it began. Another spot, or a face struck too far from the crack,
    /// starts a new crack. Returns true when this blow breaks it, and the crack is then gone.
    pub fn strike(&mut self, (spot, at): (Spot, DVec3), need: u8) -> bool {
        let near = spot != Spot::Face || self.at.distance(at) <= FACE_SPAN;
        if self.on != Some(spot) || !near {
            *self = Crack {
                on: Some(spot),
                at,
                need: need.max(1),
                ..default()
            };
        }
        self.idle = 0.0;
        self.blows += 1;
        let broke = self.blows >= self.need;
        if broke {
            *self = Crack::default();
        }
        broke
    }

    /// Returns the stage of the crack, 0 for none to 3 for the last before the break.
    pub fn stage(&self) -> u8 {
        let need = u32::from(self.need.max(1));
        (3 * u32::from(self.blows)).div_ceil(need).min(3) as u8
    }

    /// Ages the crack by `dt` seconds and forgets it once no blow came for [`CRACK_IDLE`].
    pub fn age(&mut self, dt: f32) {
        self.idle += dt;
        if self.idle >= CRACK_IDLE {
            *self = Crack::default();
        }
    }
}

/// Returns the blows a stone of `mohs` hardness takes to break under a pick `surplus` tiers above
/// what it needs: one, and one more for each [`MOHS_PER_BLOW`] of hardness, a blow fewer for each
/// tier of surplus, from 1 to [`MOST_BLOWS`].
pub fn blows_to_break(mohs: f32, surplus: u8) -> u8 {
    let blows = 1 + (mohs.max(0.0) / MOHS_PER_BLOW).ceil() as u8;
    blows.saturating_sub(surplus).clamp(1, MOST_BLOWS)
}

/// Returns what a blow on `mineral` meets, as the sound and the flecks know it: the clear crystals
/// and glasses ring as crystal, every other stone and ore as stone.
pub fn outer_of(mineral: Mineral) -> Outer {
    match mineral {
        Mineral::Quartz
        | Mineral::Amethyst
        | Mineral::Corundum
        | Mineral::Moissanite
        | Mineral::Lonsdaleite
        | Mineral::Obsidian
        | Mineral::Ice => Outer::Crystal,
        _ => Outer::Stone,
    }
}

/// Returns the Mohs hardness a blow on `outer` of `mineral` meets: soil is soft whatever lies under
/// it.
pub fn mohs(outer: Outer, mineral: Mineral) -> f32 {
    match outer {
        Outer::Soil => SOIL_MOHS,
        _ => mineral.material().hardness,
    }
}

/// Run condition: a crack is under way.
pub fn cracking(crack: Res<Crack>) -> bool {
    crack.on.is_some()
}

/// Ages the crack under way by the frame time.
pub fn fade(time: Res<Time>, mut crack: ResMut<Crack>) {
    crack.age(time.delta_secs());
}
