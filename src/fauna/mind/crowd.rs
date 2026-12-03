//! What stands in the way of an animal besides the ground: the other animals, the robots, the mouths
//! of caves and the grounds of the habitat of the base, as discs in its frame, and the rocks, trees,
//! props and buildings its whiskers felt.

use bevy::math::Vec2;

use super::ring::{HARD, Ring, SLOTS};
use super::tune::{BESIDE, SOFT};
use crate::fauna::bulk::capsule;
use crate::life::body::Body;

/// Cosine of the least half angle a disc closes: half the gap between two ways of the ring.
const NARROW: f32 = 0.966;

/// Something round in the way, in the frame of the animal.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Disc {
    /// Its middle, `(x, z)`.
    pub at: Vec2,
    /// Its radius in metres.
    pub radius: f32,
    /// How dangerous walking into it is: [`HARD`] for the mouth of a cave, less for a body.
    pub level: f32,
    /// True for a place no animal walks into even when what it goes for is inside: the habitat.
    pub firm: bool,
}

/// How much room the body of an animal takes and how far it looks.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Girth {
    /// Radius of its body in metres.
    pub radius: f32,
    /// Metres within which a thing in the way closes the way: one stride.
    pub near: f32,
    /// Metres within which a thing in the way warns.
    pub far: f32,
}

impl Girth {
    /// Returns the room a body of `body` takes, its probes reaching `reach` metres near and that much
    /// farther again.
    pub fn of(body: &Body, reach: (f32, f32)) -> Self {
        Self {
            radius: capsule(body.length, body.height).0,
            near: reach.0,
            far: reach.0 + reach.1,
        }
    }
}

/// Marks in `ring` the ways `discs` stand in for a body of `girth` at `at` that goes to `goal`: a disc
/// within a stride is as dangerous as it says, a farther one warns. A disc the goal lies in or beside
/// is not in the way, unless it is firm: it is what the animal goes for.
pub fn crowd(ring: &mut Ring, (at, goal): (Vec2, Vec2), girth: &Girth, discs: &[Disc]) {
    for disc in discs {
        let gap = disc.at - at;
        let metres = gap.length();
        let room = disc.radius + girth.radius;
        let sought = !disc.firm && goal.distance(disc.at) < room + BESIDE;
        if sought || metres < 1e-3 || metres - room > girth.far {
            continue;
        }
        let half = (room / metres).min(1.0).asin();
        let level = if metres - room < girth.near {
            disc.level
        } else {
            disc.level * SOFT
        };
        ring.shun(gap / metres, half.cos().min(NARROW), level);
    }
}

/// Marks in `ring` the ways the whiskers of a body of `girth` felt a solid thing in, `solid` being the
/// free metres along each way: closed within a stride, with a warning on the ways beside it, since a
/// whisker is thinner than the body, and a warning farther on.
pub fn whiskers(ring: &mut Ring, solid: &[f32; SLOTS], girth: &Girth) {
    for (i, free) in solid.iter().enumerate() {
        let level = match free - girth.radius {
            clear if clear < girth.near => HARD,
            clear if clear < girth.far => SOFT,
            _ => continue,
        };
        ring.danger[i] = ring.danger[i].max(level);
        if level >= HARD {
            for side in [(i + SLOTS - 1) % SLOTS, (i + 1) % SLOTS] {
                ring.danger[side] = ring.danger[side].max(SOFT);
            }
        }
    }
}
