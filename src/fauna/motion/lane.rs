//! Lanes: each foot keeps to its own side of the body and behind the foot ahead of it on that side.
//!
//! A foot lands no nearer the midline than half its rest offset or one shin width, so turning, a
//! sideways step or the slope a body leans on never sends it under the body or across the other feet.
//! A foot lands at least its shin and its neighbour's shin, with room, behind the foot ahead of it on
//! the same side. When its stride carries it further, as a hind foot overreaches a fore foot at speed,
//! it passes beside that foot, outside it and as far ahead as its stride carries it, as a trotting
//! horse's hind feet do. Knees that point forward or back bend a little out, and where the knees of
//! the fore and hind legs of one side, which point at each other, would still meet, the later one
//! swings out of the way (see [`super::clear`]). A foot sweeps no further through its stance than
//! part of the way to the hip of the leg next to it, so the fore foot of a side has lifted before the
//! hind foot reaches where it stood.

use bevy::math::Vec3;

use super::gait::ramp;
use super::rig::Motion;
use super::root::heading;
use super::tune::{GAP, HUG, SPLAY, SWEEP};
use crate::life::body::{Body, Knee, Leg};

/// The lane a foot keeps, all on the ground plane.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Lane {
    /// A point of the midline of the body.
    pub mid: Vec3,
    /// Level unit vector from the midline out to the side of the foot.
    pub out: Vec3,
    /// Level unit vector ahead along the heading.
    pub fwd: Vec3,
    /// Least distance in metres from the midline a foot lands at.
    pub lane: f32,
    /// Where the foot ahead on the same side stands or lands, and the least gap in metres to keep
    /// behind it.
    pub front: Option<(Vec3, f32)>,
}

impl Lane {
    /// Returns the landing point `p` kept in the lane: moved out to it from the midline, then back
    /// behind the foot ahead when it would land on it, or out beside it, where its stride put it,
    /// when it reaches well past it. A foot that passes is never held back: it would land short and
    /// stretch out of reach of its hip before its stance ends.
    pub fn keep(&self, p: Vec3) -> Vec3 {
        let side = (p - self.mid).dot(self.out);
        let p = p + self.out * (self.lane - side).max(0.0);
        let Some((front, gap)) = self.front.filter(|&(_, gap)| gap > 0.0) else {
            return p;
        };
        let past = (p - front).dot(self.fwd) + gap;
        let beside = ramp(2.0 * gap, 3.0 * gap, past);
        let back = past.clamp(0.0, 2.0 * gap) * (1.0 - beside);
        p - self.fwd * back + self.out * gap * beside
    }

    /// Returns whether a foot at `p` has drifted into the inner half of its lane, toward the midline:
    /// a planted foot there steps out again.
    pub fn crossed(&self, p: Vec3) -> bool {
        (p - self.mid).dot(self.out) < 0.5 * self.lane
    }
}

/// Returns the way the knee of `leg` points in the frame of its body: forward or back and out by
/// [`SPLAY`], or up and out for an insect.
pub fn bend(leg: &Leg) -> Vec3 {
    let side = f32::from(leg.side);
    match leg.knee {
        Knee::Forward => Vec3::new(SPLAY[0] * side, 0.0, -1.0),
        Knee::Back => Vec3::new(SPLAY[1] * side, 0.0, 1.0),
        Knee::Out => Vec3::new(side, 1.0, 0.0),
    }
}

/// Returns the width in metres of the shin of `leg` of `body`, or of its thigh when it has no shin.
fn shin(body: &Body, leg: &Leg) -> f32 {
    let bone = leg.bones.get(1).or(leg.bones.first());
    bone.and_then(|&b| body.parts.get(usize::from(b)))
        .map_or(0.0, |p| p.size.x.min(p.size.z))
}

/// Returns the lane of foot `i` of `body` in `m`: its side of the midline under the root, and the
/// foot of the leg one rank ahead on the same side, where it lands.
pub fn lane(m: &Motion, body: &Body, i: usize) -> Lane {
    let leg = &body.legs[i];
    let yaw = heading(m);
    let width = shin(body, leg);
    let ahead = body
        .legs
        .iter()
        .position(|l| l.side == leg.side && l.rank + 1 == leg.rank);
    let front = ahead.and_then(|j| {
        let gap = GAP * 0.5 * (width + shin(body, &body.legs[j]));
        m.feet.get(j).map(|f| (f.to, gap))
    });
    Lane {
        mid: m.root.at,
        out: yaw * Vec3::X * f32::from(leg.side),
        fwd: yaw * Vec3::NEG_Z,
        lane: (HUG * leg.rest.x.abs()).max(width),
        front,
    }
}

/// Returns the most metres a foot of `body` in `m` travels through its stance: [`SWEEP`] of the least
/// distance along the body between the hips of two neighbouring legs of one side, so that their feet
/// never pass each other and their legs never cross. It is infinite for a body with no such pair.
pub fn sweep(m: &Motion, body: &Body) -> f32 {
    let hip = |l: &Leg| {
        l.bones
            .first()
            .and_then(|&b| m.frame.rest.get(usize::from(b)))
            .map_or(0.0, |r| r.0.z)
    };
    let legs = &body.legs;
    let pairs = legs.iter().flat_map(|a| {
        legs.iter()
            .filter(move |b| b.side == a.side && b.rank == a.rank.saturating_add(1))
            .map(move |b| (hip(b) - hip(a)).abs())
    });
    SWEEP * pairs.fold(f32::INFINITY, f32::min)
}
