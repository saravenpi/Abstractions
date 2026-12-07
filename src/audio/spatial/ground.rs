//! The ground between a source and the listener: whether the source is under water, and whether a
//! hill, or the rock over a cave, hides it from the ears.

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;

use super::listen::Listener;
use super::spot::{Between, Origin};
use super::tune::{DEEP, SIGHT};
use crate::player::above_sea;
use crate::space::{Anchor, Frame};
use crate::world::Terrain;

/// The ground between a source and the listener.
#[derive(SystemParam)]
pub struct Ground<'w> {
    /// The frame of the render anchor.
    anchor: Option<Res<'w, Anchor>>,
    /// The ground and the sea.
    terrain: Option<Res<'w, Terrain>>,
}

impl Ground<'_> {
    /// Returns what lies between `from` and the `listener` when nothing hides it: whether the
    /// source is under water. A sound the body holds is in the listener's own medium.
    pub fn open(&self, from: Origin) -> Between {
        let (Some(at), Some(anchor), Some(terrain)) = (
            placed(from),
            self.anchor.as_deref(),
            self.terrain.as_deref(),
        ) else {
            return Between::default();
        };
        let surface = matches!(anchor.frame, Frame::Surface(_));
        Between {
            wet: surface && above_sea(anchor, terrain.globe(), at) < -DEEP,
            hidden: false,
        }
    }

    /// Returns `open` with whether the ground hides `from` from the `listener`: a line of terrain
    /// samples, so ask it only of a sound that is heard at all.
    pub fn hide(&self, listener: &Listener, from: Origin, open: Between) -> Between {
        let (Some(at), Some(anchor), Some(terrain)) = (
            placed(from),
            self.anchor.as_deref(),
            self.terrain.as_deref(),
        ) else {
            return open;
        };
        let surface = matches!(anchor.frame, Frame::Surface(_));
        let over = |p: Vec3| {
            let chart = terrain.locate(anchor.to_frame(p));
            chart.y - terrain.height(chart.x, chart.z)
        };
        Between {
            hidden: surface && hidden(over, listener.at, at),
            ..open
        }
    }
}

/// Returns where a source of the world is, or nothing for one with no place or one the body holds.
fn placed(from: Origin) -> Option<Vec3> {
    match from {
        Origin::At(at, _) | Origin::Arrived(at, _) => Some(at),
        Origin::Flat | Origin::Held(..) => None,
    }
}

/// Returns whether the ground hides `to` from `from`: whether a point read along the line between
/// them, away from both ends, lies under the ground. `over` gives the height of a point over it.
/// Ears under the ground stand in a cave, which the height of the ground cannot draw: a source in
/// the cave with them is open, and one over the ground is behind the rock.
pub fn hidden(over: impl Fn(Vec3) -> f32, from: Vec3, to: Vec3) -> bool {
    if over(from) < 0.0 {
        return over(to) >= 0.0;
    }
    let length = from.distance(to);
    let (points, margin) = SIGHT;
    (1..points).any(|k| {
        let along = k as f32 / points as f32;
        let metres = along * length;
        metres > margin && length - metres > margin && over(from.lerp(to, along)) < 0.0
    })
}
