//! What the separation of creatures reads of one animal: its trunk, a capsule along its heading from its
//! drawn rump to its drawn nose, and its tail, a thinner capsule from the first to the last joint of the
//! tail as it sways now. Both are in planet axes, so two animals in two frames meet in one space.

use bevy::math::{DVec3, Vec2, Vec3};
use bevy::prelude::*;

use super::math::grounded;
use super::tune::LASH_GIRTH;
use crate::fauna::attack::Drawn;
use crate::fauna::beast::Beast;
use crate::fauna::motion::frame::Kind;
use crate::fauna::place::Spot;
use crate::life::Species;

/// The axis of a capsule in planet axes, one end then the other, and its radius in metres.
pub(super) type Rod = (DVec3, DVec3, f32);

/// Snapshot of one living drawn creature for pairwise and player separation passes.
#[derive(Clone, Copy)]
pub(in crate::fauna) struct Actor {
    /// Entity of the living beast.
    pub(in crate::fauna) entity: Entity,
    /// Index of its species in the planet life list.
    pub(in crate::fauna) species: usize,
    /// Horizontal offset accumulated from pairwise and robot pushes in local XZ.
    pub(in crate::fauna) shift: Vec2,
    /// Root position in planet axes.
    pub(in crate::fauna) pos: DVec3,
    /// Front end of the axis of its capsule in planet axes, behind its drawn nose by its radius.
    pub(in crate::fauna) nose: DVec3,
    /// Back end of the axis of its capsule in planet axes, ahead of its drawn rump by its radius.
    pub(in crate::fauna) tail: DVec3,
    /// Radius of its capsule in metres.
    pub(in crate::fauna) rad: f32,
    /// First and last joints of its tail in planet axes, the axis of its tail capsule, none without a tail.
    pub(in crate::fauna) lash: Option<(DVec3, DVec3)>,
    /// Radius of its tail capsule in metres.
    pub(in crate::fauna) lash_rad: f32,
    /// Minimum radial distance from the planet centre in metres.
    pub(in crate::fauna) r_min: f64,
    /// Maximum radial distance from the planet centre in metres.
    pub(in crate::fauna) r_max: f64,
    /// Body mass in kilograms, clamped to at least 1 kg.
    pub(in crate::fauna) mass: f32,
    /// Tangent frame the beast steps in.
    pub(in crate::fauna) spot: Spot,
}

/// Returns the first and the last joint of the tail of `beast` in planet axes, none without a tail.
fn lash(beast: &Beast) -> Option<(DVec3, DVec3)> {
    let strand = beast.motion.strands.iter().find(|s| s.kind == Kind::Tail);
    let ends = strand.and_then(|s| s.points.first().zip(s.points.last()));
    ends.map(|(&first, &last)| (beast.spot.planet(first), beast.spot.planet(last)))
}

/// Returns the trunk of `beast`, an animal of `spec`: the axis of its capsule along its heading, from
/// behind its drawn nose to ahead of its drawn rump by its radius, in planet axes, and that radius.
fn trunk(beast: &Beast, spec: &Species) -> Rod {
    let pos = beast.spot.planet(beast.motion.root.at);
    let (front, back, rad) = Drawn::of(beast, spec).spine();
    let ahead = beast.spot.rot * (beast.motion.root.turn * Vec3::NEG_Z).as_dvec3();
    (
        pos + ahead * f64::from(front),
        pos - ahead * f64::from(back),
        rad,
    )
}

/// Returns the axis the minds of other animals steer round for `beast` of `spec`, in planet axes: from
/// its nose to the tip of its tail, or to its rump without a tail, and the radius of its body.
pub(in crate::fauna) fn axis(beast: &Beast, spec: &Species) -> ((DVec3, DVec3), f32) {
    let (nose, rump, rad) = trunk(beast, spec);
    ((nose, lash(beast).map_or(rump, |(_, tip)| tip)), rad)
}

impl Actor {
    /// Returns the snapshot of the living `beast`, an animal of species `index` that is `spec`: its
    /// trunk runs along its heading from its drawn rump to its drawn nose, as tall as its body when it
    /// goes on the ground and as thick as itself when it does not, and its tail follows its tail joints.
    pub(in crate::fauna) fn of(
        entity: Entity,
        beast: &Beast,
        (index, spec): (usize, &Species),
    ) -> Self {
        let pos = beast.spot.planet(beast.motion.root.at);
        let (nose, tail, rad) = trunk(beast, spec);
        let (r, tall) = (pos.length(), (spec.body.height + rad).max(0.5));
        let (below, above) = if grounded(spec.body.locomotion) {
            (0.0, tall)
        } else {
            (rad, rad)
        };
        Self {
            entity,
            species: index,
            shift: Vec2::ZERO,
            pos,
            nose,
            tail,
            rad,
            lash: lash(beast),
            lash_rad: LASH_GIRTH * rad,
            r_min: r - f64::from(below),
            r_max: r + f64::from(above),
            mass: spec.history.mass.max(1.0),
            spot: beast.spot,
        }
    }

    /// Moves the snapshot by `push`, metres in the XZ of its frame, and adds `push` to its shift, so
    /// the next pass meets it where this one left it.
    pub(super) fn nudge(&mut self, push: Vec2) {
        let by = self.spot.rot * DVec3::new(f64::from(push.x), 0.0, f64::from(push.y));
        self.shift += push;
        self.pos += by;
        self.nose += by;
        self.tail += by;
        self.lash = self.lash.map(|(first, last)| (first + by, last + by));
    }
}
