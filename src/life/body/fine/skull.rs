//! Skulls: the solid form of a head, lofted from its nose to the back of its skull over the profile
//! of its face (`head::Face`). It is two bodies that meet at the mouth line: the skull proper, from
//! the bridge of the nose and the crown down to the mouth, and the lower jaw under it, as wide and as
//! long as the skull over it and deepest at its angle under the hinge. The two overlap a little, so
//! a closed mouth shows as a groove. The head lies along Z with its muzzle towards -Z, as in the
//! body.

mod hold;

use bevy::math::{Vec2, Vec3};

use super::math::{ease, lerp};
use super::tune::{BACK_CAP, BITE, JAW_BACK, JAW_CAP, JAW_FROM, JAW_WIDE, NOSE_CAP, SEAM};
use crate::life::Guild;
use crate::life::body::Part;
use crate::life::body::head::{Face, jawed};

/// The solid form of one head.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Skull {
    /// Half extents of the head in metres.
    pub half: Vec3,
    /// The face of the head.
    pub face: Face,
    /// True when the lower jaw is part of the head, false when it is a part of its own that opens.
    whole: bool,
}

/// Returns how wide an end that closes round is, from 0 at the end to 1 where the cap is over, at the
/// share `end` of the cap.
fn cap(end: f32) -> f32 {
    (1.0 - (1.0 - end.clamp(0.0, 1.0)).powi(2)).max(0.0).sqrt()
}

impl Skull {
    /// Returns the skull of the head `part` of a species that eats as `guild`.
    pub fn of(part: &Part, guild: Guild) -> Self {
        Self {
            half: part.size * 0.5,
            face: Face::read(part.taper, guild),
            whole: !jawed(guild),
        }
    }

    /// Returns the shares along the head between which the lower jaw lies: from the chin to its
    /// angle behind the hinge.
    pub fn span(&self) -> (f32, f32) {
        (JAW_FROM, self.face.hinge() + JAW_BACK)
    }

    /// Returns the height of the underside of the skull and of the top of the lower jaw at the share
    /// `t` of the length, in half heights of the head: they overlap about the mouth line, and behind
    /// the hinge the underside of the skull drops to the throat.
    pub fn bite(&self, t: f32) -> [f32; 2] {
        let hinge = self.face.hinge();
        let at = t.min(hinge);
        let lips = self.face.lips(at);
        let lap = BITE * (lips - self.face.chin(at));
        let floor = lerp(lips - lap, self.face.chin(t), ease((t - hinge) / SEAM));
        [floor, lips + lap]
    }

    /// Returns the middle and the half width and half height of a ring at the share `t` of the
    /// length that spans the heights `low` to `high`, `wide` of the half width of the head, scaled
    /// by `cap` about its middle.
    fn section(&self, [low, high]: [f32; 2], wide: f32, (t, cap): (f32, f32)) -> (Vec3, Vec2) {
        let heart = Vec3::new(
            0.0,
            0.5 * (low + high) * self.half.y,
            (2.0 * t - 1.0) * self.half.z,
        );
        let half = Vec2::new(wide * self.half.x, 0.5 * (high - low) * self.half.y);
        (heart, half * cap)
    }

    /// Returns the middle and the half width and half height of the ring of the skull at the share
    /// `t` of the length, 0 at the nose. Both ends close round.
    pub fn upper(&self, t: f32) -> (Vec3, Vec2) {
        let end = (t / NOSE_CAP).min((1.0 - t) / BACK_CAP);
        let span = [self.bite(t)[0], self.face.crown(t)];
        self.section(span, self.face.wide(t), (t, cap(end)))
    }

    /// Returns the middle and the half width and half height of the ring of the lower jaw at the
    /// share `t` of the length of the head. It closes round at the chin and behind the hinge, and is
    /// nothing outside them.
    pub fn lower(&self, t: f32) -> (Vec3, Vec2) {
        let (from, to) = self.span();
        let end = (t - from).min(to - t) / JAW_CAP;
        let span = [self.face.chin(t), self.bite(t)[1]];
        self.section(span, JAW_WIDE * self.face.wide(t), (t, cap(end)))
    }

    /// Returns the point of the surface of the skull at the share `t` of the length and `turn`
    /// radians around the ring from the right side, a quarter turn being the top.
    pub fn at(&self, t: f32, turn: f32) -> Vec3 {
        let (heart, half) = self.upper(t);
        let power = self.face.power(t);
        let curve = |v: f32| v.signum() * v.abs().powf(2.0 / power);
        heart + Vec3::new(half.x * curve(turn.cos()), half.y * curve(turn.sin()), 0.0)
    }
}
