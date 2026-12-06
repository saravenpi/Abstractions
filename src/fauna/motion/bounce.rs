//! The bounce of a walking body: its hips, its chest and its head ride as three balls offset in time.
//!
//! Each girdle drops as its own legs take the weight and rises between their footfalls, so the hips and
//! the chest bob out of step and the body pitches between them; the head is a third, smaller ball that
//! lags the chest, and it is held level against the pitch (Miller, "Animating Four-Legged Beasts",
//! https://gamedeveloper.com/art/animating-four-legged-beasts; Coros et al. 2011,
//! https://www.cs.ubc.ca/~van/papers/2011-TOG-quadruped/paper.pdf). A light body bounces and a heavy
//! one lumbers. At a gallop the back arches and stretches with the stride: the neck, the tail and the
//! hips swing with it.

use std::f32::consts::{PI, TAU};

use bevy::math::{Quat, Vec3};

use super::frame::Kind;
use super::lag::paced;
use super::rig::Motion;
use super::root::heading;
use super::tune::{BOB, BOUNCE, CHEST_LAG, FLEX, HEAD_LAG, HEAD_SHARE};
use crate::life::body::Body;

/// How a walking body rides over its feet this step. All zero is a body that stands.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Bounce {
    /// Metres the middle of the body rises over its hold, negative down.
    pub lift: f32,
    /// Radians the body pitches nose up as its chest rises over its hips.
    pub pitch: f32,
    /// Metres the head rises on its own ball.
    pub head: f32,
    /// Radians the back arches, its ends down; negative stretches it, its ends up.
    pub flex: f32,
}

/// Returns the share of a stride by which leg `i` of `body` lags the stride clock of `m`: the legs of a
/// body that paces step side by side.
pub fn delay(m: &Motion, body: &Body, i: usize) -> f32 {
    let leg = &body.legs[i];
    let ranks = body.legs.iter().map(|l| l.rank + 1).max().unwrap_or(1);
    match m.frame.paces {
        true => paced(leg.side),
        false => m.clock.lag(body.legs.len(), ranks, leg.rank, leg.side),
    }
}

/// Returns the weight a foot at its own phase `p` carries over its mean through a stride of duty factor
/// `duty`: a half sine over its stance, none in its swing.
fn load(p: f32, duty: f32) -> f32 {
    let duty = duty.clamp(0.05, 1.0);
    let on = if p < duty { (PI * p / duty).sin() } else { 0.0 };
    on - 2.0 * duty / PI
}

/// Returns the height of the ball of the legs of `rank` of `body` in `m`, `late` strides behind the
/// clock, per unit of bob: low while its legs carry the weight.
fn ball(m: &Motion, body: &Body, rank: u8, late: f32) -> f32 {
    let legs = (0..body.legs.len()).filter(|&i| body.legs[i].rank == rank);
    let (sum, count) = legs.fold((0.0, 0.0), |(sum, count), i| {
        let p = m.clock.own(delay(m, body, i) + late);
        (sum + load(p, m.clock.duty), count + 1.0)
    });
    -sum / f32::max(count, 1.0)
}

/// Returns how far along the body the hips of the legs of `rank` of `body` in `m` lie at rest, in
/// metres toward the tail.
fn girdle(m: &Motion, body: &Body, rank: u8) -> f32 {
    let hips = body.legs.iter().filter(|l| l.rank == rank);
    let (sum, count) = hips.fold((0.0, 0.0), |(sum, count), l| {
        let at = l
            .bones
            .first()
            .and_then(|&b| m.frame.rest.get(usize::from(b)));
        (sum + at.map_or(0.0, |r| r.0.z), count + 1.0)
    });
    sum / f32::max(count, 1.0)
}

/// Returns the bounce of `body` in `m`, `walking` from 0 standing to 1 on the move: the hips ride the
/// ball of the hind legs and the chest that of the fore legs [`CHEST_LAG`] behind, the body lifted and
/// pitched to lie on both; the head rides [`HEAD_SHARE`] of the chest's ball [`HEAD_LAG`] behind it.
/// The bob is [`BOB`] hip heights, scaled by [`BOUNCE`] from light to heavy.
pub fn bounce(m: &Motion, body: &Body, walking: f32) -> Bounce {
    let last = body.legs.iter().map(|l| l.rank).max().unwrap_or(0);
    let heft = m.tune.heft();
    let size = body.height.max(0.05) * BOB * walking * (BOUNCE[0] + (BOUNCE[1] - BOUNCE[0]) * heft);
    let lag = CHEST_LAG * f32::from(u8::from(last > 0));
    let (hips, chest) = (
        size * ball(m, body, last, 0.0),
        size * ball(m, body, 0, lag),
    );
    let (aft, fore) = (girdle(m, body, last), girdle(m, body, 0));
    let pitch = match aft - fore > 1e-3 {
        true => ((chest - hips) / (aft - fore)).atan(),
        false => 0.0,
    };
    Bounce {
        lift: chest + pitch.tan() * fore,
        pitch,
        head: HEAD_SHARE * size * ball(m, body, 0, lag + HEAD_LAG),
        flex: FLEX * m.clock.mix.gallop * walking * (TAU * m.clock.phase).cos(),
    }
}

/// Bends the rest joints `rest` of a chain of `kind` in `m` with its bounce: a neck and a tail swing
/// about their roots as the back arches, both ends down, and the tip of a neck is held at the height
/// of the head's own ball instead of where the bob of the body carries it.
pub fn arch(m: &Motion, kind: Kind, rest: &mut [Vec3]) {
    let b = m.root.bounce;
    let (sign, steady) = match kind {
        Kind::Neck => (-1.0, 1.0),
        Kind::Tail => (1.0, 0.0),
        _ => return,
    };
    let Some(&anchor) = rest.first() else {
        return;
    };
    let bend = Quat::from_axis_angle(m.root.turn * Vec3::X, sign * b.flex);
    rest.iter_mut()
        .skip(1)
        .for_each(|p| *p = anchor + bend * (*p - anchor));
    let ahead = heading(m) * Vec3::NEG_Z;
    if let Some(tip) = rest.last_mut() {
        let carried = b.lift + b.pitch.sin() * (*tip - m.root.at).dot(ahead);
        tip.y += steady * (b.head - carried);
    }
}
