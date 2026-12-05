//! The rock a growth of a cave rests on: the faces of the tube it grows in, and the seat that sets a
//! crystal, a fungus, a vine or a drip on them so that no point of its foot hangs in the air.

use avian3d::prelude::*;
use bevy::prelude::*;

use crate::world::caves::buf::ShellBuf;
use crate::world::caves::mesh::tubes;
use crate::world::caves::plan::CavePlan;

/// Metres a ray looks for the rock past the point it starts from.
const REACH: f32 = 40.0;

/// Metres the foot that would float the most is sunk into the rock, so a seated growth never shows a
/// gap at its foot.
pub const BITE: f32 = 0.04;

/// The faces of the rock of a cave, as one triangle mesh that rays find.
pub struct Rock(Collider);

impl Rock {
    /// Returns the rock of the tubes of `plan`: its main tube and its alcoves, swept, skinned, opened
    /// into each other and closed exactly as its shell is.
    pub fn of(plan: &CavePlan) -> Self {
        Self::from_buf(&tubes(plan).buf)
    }

    /// Returns the rock of the faces held in `buf`.
    pub fn from_buf(buf: &ShellBuf) -> Self {
        Self(buf.solid())
    }

    /// Returns the metres from `from` along the unit `way` to the first face of the rock, if any.
    pub fn reach(&self, from: Vec3, way: Vec3) -> Option<f32> {
        let hit = self
            .0
            .cast_ray(Vec3::ZERO, Quat::IDENTITY, from, way, REACH, false);
        hit.map(|(far, _)| far)
    }

    /// Returns `base` moved along the unit `toward`, the way from the growth to the rock it stands on,
    /// so that every point of `feet`, given from `base`, lies in the rock and the one that floated the
    /// most lies [`BITE`] into it. Each foot finds the rock by a ray started `lift` metres back from it,
    /// which must lie inside the cave. A growth with no rock under any foot stays where it is.
    pub fn seat(&self, base: Vec3, feet: &[Vec3], (toward, lift): (Vec3, f32)) -> Vec3 {
        let gap = |foot: &Vec3| {
            let at = base + *foot;
            self.reach(at - toward * lift, toward).map(|far| far - lift)
        };
        let most = feet.iter().filter_map(gap).reduce(f32::max);
        most.map_or(base, |most| base + toward * (most + BITE))
    }

    /// Returns `base` seated as [`Rock::seat`] does, but only when every point of `feet` finds the rock
    /// within `slack` metres of it: a growth whose foot reaches over an opening or past an edge has no
    /// seat there.
    pub fn fit(
        &self,
        base: Vec3,
        feet: &[Vec3],
        (toward, lift): (Vec3, f32),
        slack: f32,
    ) -> Option<Vec3> {
        let gap = |foot: &Vec3| {
            let from = base + *foot - toward * lift;
            self.reach(from, toward)
                .map(|far| far - lift)
                .filter(|gap| gap.abs() <= slack)
        };
        let gaps: Option<Vec<f32>> = feet.iter().map(gap).collect();
        let most = gaps?.into_iter().reduce(f32::max)?;
        Some(base + toward * (most + BITE))
    }
}
