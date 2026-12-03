//! The drawn body at rest, measured for the attacks and the collisions: how far ahead of its root its
//! solid parts reach, how far behind, how far its tail and its front feet go. The reach of an attack,
//! the capsule of the body and the push off a robot all read these, so a robot is never held off,
//! nor struck, from where the mesh shows nothing.

use bevy::math::{Vec3, Vec3Swizzles};

use super::touch::{Rod, rod};
use crate::fauna::beast::Beast;
use crate::fauna::bulk::capsule;
use crate::fauna::motion::rest::Place;
use crate::life::Species;
use crate::life::body::{Body, Part, PartKind};

/// A body and where each of its parts rests in the body frame: +Y up, -Z ahead, the origin on the
/// ground under its root.
#[derive(Debug, Clone, Copy)]
pub struct Drawn<'a> {
    /// The body.
    pub body: &'a Body,
    /// The rest place of each of its parts, in the order of the parts.
    pub rest: &'a [Place],
}

/// Returns true for a part a robot cannot stand in: not a tail, a feeler, a wing, a fin or a
/// tentacle, which are thin and swing.
fn solid(part: &Part) -> bool {
    let thin = [
        PartKind::Tail,
        PartKind::Antenna,
        PartKind::Wing,
        PartKind::Fin,
        PartKind::Tentacle,
    ];
    !thin.contains(&part.kind)
}

impl<'a> Drawn<'a> {
    /// Returns the body of `beast`, an animal of `species`, at rest.
    pub fn of(beast: &'a Beast, species: &'a Species) -> Self {
        Self {
            body: &species.body,
            rest: &beast.motion.frame.rest,
        }
    }

    /// Returns the most `measure` gives over the rods of the parts `pick` keeps, at rest, and 0 with
    /// no such part.
    pub(in crate::fauna::attack) fn most(
        &self,
        pick: impl Fn(&Part) -> bool,
        measure: impl Fn(&Rod) -> f32,
    ) -> f32 {
        let parts = self.body.parts.iter().zip(self.rest);
        parts
            .filter(|&(part, _)| pick(part))
            .map(|(part, &(at, turn))| measure(&rod(part, (at, turn, Vec3::ONE))))
            .fold(0.0, f32::max)
    }

    /// Returns the metres ahead of the root the solid parts reach: the nose, or the horns past it,
    /// and never less than the girth of the body.
    pub fn fore(&self) -> f32 {
        let girth = capsule(self.body.length, self.body.height).0;
        self.most(solid, |r| r.radius - r.from.z.min(r.to.z))
            .max(girth)
    }

    /// Returns the metres behind the root the solid parts reach: the rump, without the tail, and
    /// never less than the girth of the body.
    pub fn aft(&self) -> f32 {
        let girth = capsule(self.body.length, self.body.height).0;
        self.most(solid, |r| r.radius + r.from.z.max(r.to.z))
            .max(girth)
    }

    /// Returns the metres from the root the tip of the tail lies along the ground, 0 without a tail.
    pub fn tail(&self) -> f32 {
        let far = |r: &Rod| r.radius + r.from.xz().length().max(r.to.xz().length());
        self.most(|part| part.kind == PartKind::Tail, far)
    }

    /// Returns the metres ahead of the root a front foot goes when it is thrown `share` of its leg
    /// ahead of where it stands, 0 without front legs.
    pub fn paw(&self, share: f32) -> f32 {
        let front = self.body.legs.iter().find(|leg| leg.rank == 0);
        front.map_or(0.0, |leg| {
            share * leg.lengths.iter().sum::<f32>() - leg.rest.z
        })
    }

    /// Returns the capsule of the body as collisions meet it: the metres ahead of and behind the root
    /// of the two ends of its axis, and its radius. It runs from the rump to the nose.
    pub fn spine(&self) -> (f32, f32, f32) {
        let radius = capsule(self.body.length, self.body.height).0;
        (
            (self.fore() - radius).max(0.0),
            (self.aft() - radius).max(0.0),
            radius,
        )
    }
}
