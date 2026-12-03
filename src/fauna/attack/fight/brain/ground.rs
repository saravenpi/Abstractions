//! The ground a fight is on. A waiting animal circles only where the ring around the robot stays on
//! ground it can stand on: no point over a ledge, none outside the chamber of its cave. A run at the
//! robot starts only along clear ground: no drop and no rock or trunk across its line.

use bevy::math::{Vec2, Vec3, Vec3Swizzles};

use super::tune::{DROP, RUN_STEP};
use crate::fauna::beast::Beast;
use crate::fauna::cave::{CaveBound, floor_or};
use crate::fauna::mind::ring::{SLOTS, way};
use crate::life::Species;
use crate::world::Terrain;

/// The ground around an animal, in its frame.
pub struct Floor<'a> {
    /// Height of the ground under a point: the floor of its chamber for an animal of a cave.
    pub ground: &'a dyn Fn(Vec2) -> f32,
    /// The chamber of the cave it lives in, if any.
    pub cave: Option<&'a CaveBound>,
    /// Metres the ground may drop between two points before it is a ledge.
    pub drop: f32,
}

impl Floor<'_> {
    /// Returns true when the point `to` is ground the animal stands on, coming from a point of
    /// height `from`: inside its chamber, and no ledge down to it.
    pub fn safe(&self, from: f32, to: Vec2) -> bool {
        let inside = self.cave.is_none_or(|c| to.distance(c.center) <= c.radius);
        inside && (self.ground)(to) > from - self.drop
    }

    /// Returns true when a run from `from` to `to` keeps on ground the animal stands on, read every
    /// [`RUN_STEP`] metres, and passes no solid thing: `solid` gives the free metres along each way
    /// of the ring of the animal.
    pub fn clear(&self, (from, to): (Vec3, Vec3), solid: &[f32; SLOTS]) -> bool {
        let run = (to - from).xz();
        let steps = (run.length() / RUN_STEP).ceil().max(1.0) as u32;
        let mut height = (self.ground)(from.xz());
        for k in 1..=steps {
            let at = from.xz() + run * (k as f32 / steps as f32);
            if !self.safe(height, at) {
                return false;
            }
            height = (self.ground)(at);
        }
        let dir = run.normalize_or_zero();
        let slot = (0..SLOTS).max_by(|a, b| way(*a).dot(dir).total_cmp(&way(*b).dot(dir)));
        slot.is_none_or(|s| solid[s] >= run.length())
    }
}

/// Which ways around the robot a waiting animal may keep to.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Room {
    /// True when circling the positive way round keeps it on ground, and the negative way.
    pub sides: [bool; 2],
    /// True when backing off from the robot does.
    pub out: bool,
}

impl Default for Room {
    fn default() -> Self {
        Self {
            sides: [true; 2],
            out: true,
        }
    }
}

impl Room {
    /// Returns the share of its top speed the animal circles at when it wants `side`: that way when
    /// it is open, the other way when only that one is, none when both are closed.
    pub fn side(&self, side: f32) -> f32 {
        let (open, other) = match side >= 0.0 {
            true => (self.sides[0], self.sides[1]),
            false => (self.sides[1], self.sides[0]),
        };
        match (open, other) {
            (true, _) => side,
            (false, true) => -side,
            (false, false) => 0.0,
        }
    }
}

/// Returns the room of an animal at `at` around the robot at `robot` on `floor`: it reads the ground
/// `step` metres along the ring each way, and `back` metres further out.
pub fn room(floor: &Floor, (at, robot): (Vec3, Vec3), (step, back): (f32, f32)) -> Room {
    let way = (robot - at).xz().normalize_or_zero();
    let around = Vec2::new(-way.y, way.x);
    let here = (floor.ground)(at.xz());
    let near = |to: Vec2| floor.safe(here, to);
    Room {
        sides: [near(at.xz() + around * step), near(at.xz() - around * step)],
        out: near(at.xz() - way * back),
    }
}

/// Returns what `then` makes of the floor `beast` of `species` stands on over `terrain`: the floor of
/// its chamber in a cave, the drawn ground outside, and no ledge deeper than [`DROP`] hip heights.
pub fn under<R>(
    beast: &Beast,
    species: &Species,
    terrain: &Terrain,
    then: impl FnOnce(&Floor) -> R,
) -> R {
    let surface = |p: Vec2| beast.spot.ground(terrain, p);
    let height = |p: Vec2| floor_or(beast.cave.as_ref(), p, &surface);
    let floor = Floor {
        ground: &height,
        cave: beast.cave.as_ref(),
        drop: (DROP.0 * species.body.height).max(DROP.1),
    };
    then(&floor)
}
