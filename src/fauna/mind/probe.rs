//! The probes of the ground: along each way of its ring an animal reads the height of the ground a
//! stride ahead, then farther, and marks the ways that end at a cliff, in water it cannot wade, on a
//! bank it cannot climb or, for a swimmer, on a bed too shallow to swim over.

use bevy::math::{Vec2, Vec3, Vec3Swizzles};

use super::ring::{HARD, Ring, SLOTS, way};
use super::tune::SOFT;

/// What a body moves through, and what it needs of it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Medium {
    /// It walks, crawls or rolls on the ground, and wades water up to `wade` metres deep.
    Land {
        /// Deepest water it wades, in metres.
        wade: f32,
    },
    /// It swims, and needs `draft` metres of water over the bed.
    Water {
        /// Least depth of water it swims in, in metres.
        draft: f32,
    },
    /// It flies or floats over the ground: no ground stops it.
    Air,
}

/// The ground under and ahead of one animal, as its probes read it.
pub struct Feet<'a> {
    /// Its root in its frame.
    pub at: Vec3,
    /// Height of the ground over `(x, z)` of its frame.
    pub ground: &'a dyn Fn(Vec2) -> f32,
    /// Height of the surface of the water in its frame, minus infinity on a dry world.
    pub sea: f32,
    /// What it moves through.
    pub medium: Medium,
    /// Rise over run of the steepest ground it walks, infinite for a body no slope stops.
    pub limit: f32,
    /// Metres it steps down at once.
    pub drop: f32,
    /// Metres to the first probe along a way, and between two probes after it.
    pub reach: (f32, f32),
    /// Probes along each way: more near a robot, one far from it.
    pub rings: u8,
    /// Want added to the ways that go uphill, for an animal that flees.
    pub uphill: f32,
}

/// What a step of ground is to a body.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Step {
    /// It goes there.
    Open,
    /// A bank too steep to climb, or a bed too shallow to swim over.
    Wall,
    /// A cliff, or water too deep to wade.
    Deadly,
}

/// Returns what the ground is to the body of `feet` between a point at height `from` and one `run`
/// metres on at height `to`. A walker already in deep water may still wade out of it.
fn step(feet: &Feet, (from, to): (f32, f32), run: f32) -> Step {
    let rise = to - from;
    match feet.medium {
        Medium::Air => Step::Open,
        Medium::Water { draft } if feet.sea - to < draft && rise > 0.0 => Step::Wall,
        Medium::Water { .. } => Step::Open,
        Medium::Land { wade } if feet.sea - to > wade && rise < 0.0 => Step::Deadly,
        Medium::Land { .. } if -rise > (feet.limit * run).max(feet.drop) => Step::Deadly,
        Medium::Land { .. } if rise > feet.limit * run => Step::Wall,
        Medium::Land { .. } => Step::Open,
    }
}

/// Probes the ground of `feet` along the unit way `dir` from the height `here` under it, and returns
/// how dangerous the way is, how steeply its first stride climbs as a share of the steepest slope it
/// walks, and how many heights were read. A cliff or deep water at any probe closes the way; a bank
/// closes it within a stride and only warns farther on.
fn along(feet: &Feet, here: f32, dir: Vec2) -> (f32, f32, u32) {
    let (mut from, mut run, mut far) = (here, feet.reach.0, feet.reach.0);
    let (mut level, mut climb) = (0.0, 0.0);
    for k in 0..u32::from(feet.rings.max(1)) {
        let to = (feet.ground)(feet.at.xz() + dir * far);
        match step(feet, (from, to), run) {
            Step::Deadly => return (HARD, 0.0, k + 1),
            Step::Wall if k == 0 => return (HARD, 0.0, 1),
            Step::Wall => level = SOFT,
            Step::Open => {}
        }
        if k == 0 {
            climb = ((to - from) / (run * feet.limit)).clamp(0.0, 1.0);
        }
        (from, run) = (to, feet.reach.1);
        far += run;
    }
    (level, climb, u32::from(feet.rings.max(1)))
}

/// Marks in `ring` the ways the ground of `feet` closes or warns of, adds the want of the uphill ways
/// of an animal that flees, and returns how many heights of the ground were read.
pub fn terrain(ring: &mut Ring, feet: &Feet) -> u32 {
    let here = (feet.ground)(feet.at.xz());
    let mut probes = 1;
    for i in 0..SLOTS {
        let (level, climb, read) = along(feet, here, way(i));
        probes += read;
        ring.danger[i] = ring.danger[i].max(level);
        if ring.interest[i] > 0.0 && climb.is_finite() {
            ring.interest[i] += feet.uphill * climb;
        }
    }
    probes
}
