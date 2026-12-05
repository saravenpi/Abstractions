//! Lanes: each foot keeps to its own side of the body and behind the foot ahead of it on that side.
//!
//! A foot lands no nearer the midline than half its rest offset or one shin width, so turning, a
//! sideways step or the slope a body leans on never sends it under the body or across the other feet.
//! A foot lands at least its shin and its neighbour's shin, with room, behind the foot ahead of it on
//! the same side. When its stride carries it further, as a hind foot overreaches a fore foot at speed,
//! it passes beside that foot, outside it and as far ahead as its stride carries it, as a trotting
//! horse's hind feet do. A swinging foot never passes the foot ahead of it on its side in the air
//! either. Knees that point forward or back bend a little out, and where two knees would still meet,
//! the later one swings out of the way (see [`super::clear`]).

use bevy::math::Vec3;

use super::gait::ramp;
use super::rig::Motion;
use super::root::heading;
use super::tune::{GAP, HUG, ROOM, SPLAY};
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
    /// Where the foot ahead on the same side lands, where it is now, and the least gap in metres to
    /// keep behind it.
    pub front: Option<(Vec3, Vec3, f32)>,
    /// Whether the foot may pass beside the foot ahead of it: false on a body of more than four legs.
    pub pass: bool,
    /// Where the foot behind on the same side is now and the least gap in metres to keep ahead of
    /// it, on a body whose feet may not pass.
    pub rear: Option<(Vec3, f32)>,
}

impl Lane {
    /// Returns the landing point `p` kept in the lane: moved out to it from the midline, then back
    /// behind the foot ahead when it would land on it, or out beside it, where its stride put it,
    /// when it reaches well past it. A foot that passes is never held back: it would land short and
    /// stretch out of reach of its hip before its stance ends. A foot that may not pass is always
    /// held back, as far as it takes. Every foot is held behind where the foot ahead lands or still
    /// stands, whichever is further back: a hind foot never lands on a fore foot about to lift.
    pub fn keep(&self, p: Vec3) -> Vec3 {
        let side = (p - self.mid).dot(self.out);
        let p = p + self.out * (self.lane - side).max(0.0);
        let Some((to, now, gap)) = self.front.filter(|&(_, _, gap)| gap > 0.0) else {
            return p;
        };
        let front = match (to - now).dot(self.fwd) <= 0.0 {
            true => to,
            false => now,
        };
        let past = (p - front).dot(self.fwd) + gap;
        let beside = ramp(2.0 * gap, 3.0 * gap, past) * f32::from(u8::from(self.pass));
        let most = if self.pass { 2.0 * gap } else { f32::INFINITY };
        let back = past.clamp(0.0, most) * (1.0 - beside);
        p - self.fwd * back + self.out * gap * beside
    }

    /// Returns `p`, a point on the path of a swinging foot, held back behind where the foot ahead of it
    /// on its side is now, by the gap it keeps: a hind foot that lifted early never overtakes the fore
    /// foot in the air. A foot that may pass and is a gap or more outside it goes on.
    pub fn behind(&self, p: Vec3) -> Vec3 {
        let Some((_, now, gap)) = self.front.filter(|&(_, _, gap)| gap > 0.0) else {
            return p;
        };
        if self.pass && (p - now).dot(self.out) >= gap {
            return p;
        }
        p - self.fwd * ((p - now).dot(self.fwd) + gap).max(0.0)
    }

    /// Returns whether the foot behind has come within its gap of a foot at `p`: a planted foot it
    /// crowds lifts and steps on, away from it.
    pub fn crowded(&self, p: Vec3) -> bool {
        self.rear
            .is_some_and(|(rear, gap)| (rear - p).dot(self.fwd) > -gap)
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
        Knee::Forward => Vec3::new(SPLAY * side, 0.0, -1.0),
        Knee::Back => Vec3::new(SPLAY * side, 0.0, 1.0),
        Knee::Out => Vec3::new(side, 1.0, 0.0),
    }
}

/// Returns the width in metres of the shin of `leg` of `body`, or of its thigh when it has no shin.
fn shin(body: &Body, leg: &Leg) -> f32 {
    let bone = leg.bones.get(1).or(leg.bones.first());
    bone.and_then(|&b| body.parts.get(usize::from(b)))
        .map_or(0.0, |p| p.size.x.min(p.size.z))
}

/// Returns the lane of foot `i` of `body` in `m`: its side of the midline under the root, the foot of
/// the leg one rank ahead on the same side, where it lands, and on a body whose feet may not pass, the
/// foot one rank behind.
pub fn lane(m: &Motion, body: &Body, i: usize) -> Lane {
    let leg = &body.legs[i];
    let yaw = m.brace.spun(heading(m));
    let width = shin(body, leg);
    let near = |rank: u8| {
        let j = body
            .legs
            .iter()
            .position(|l| l.side == leg.side && l.rank == rank)?;
        let gap = GAP * 0.5 * (width + shin(body, &body.legs[j]));
        m.feet.get(j).map(|f| (f, gap))
    };
    let front = leg
        .rank
        .checked_sub(1)
        .and_then(near)
        .map(|(f, gap)| (f.to, f.at, gap));
    let pass = body.legs.len() <= 4;
    let rear = near(leg.rank + 1)
        .filter(|_| !pass)
        .map(|(f, gap)| (f.at, gap));
    Lane {
        mid: m.root.at,
        out: yaw * Vec3::X * f32::from(leg.side),
        fwd: yaw * Vec3::NEG_Z,
        lane: (HUG * leg.rest.x.abs()).max(width),
        front,
        pass,
        rear,
    }
}

/// Returns how far in metres a foot of `body` may travel through its stance: the least room between
/// the rest points of two feet one rank apart on a side, less the gap they keep, on a body of more
/// than four legs, and unbounded on any other. Never under [`ROOM`] of that spacing.
pub fn room(body: &Body) -> f32 {
    if body.legs.len() <= 4 {
        return f32::INFINITY;
    }
    let pairs = body.legs.iter().flat_map(|hind| {
        let ahead = body
            .legs
            .iter()
            .filter(move |l| l.side == hind.side && l.rank + 1 == hind.rank);
        ahead.map(move |front| {
            let spacing = (hind.rest.z - front.rest.z).abs();
            let gap = GAP * 0.5 * (shin(body, hind) + shin(body, front));
            (spacing - gap).max(ROOM * spacing)
        })
    });
    pairs.fold(f32::INFINITY, f32::min)
}
