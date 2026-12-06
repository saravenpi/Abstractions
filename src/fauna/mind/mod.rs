//! The mind of one animal: which way it really goes, given where it wishes to go.
//!
//! Its wish comes from its herd and its mood (`super::steer`). Before it commits to a way, the mind
//! probes the ground along a ring of ways (see [`ring`] and [`probe`]), marks the ways its whiskers and
//! the bodies around it close (see [`crowd`]), and takes the best open way towards the wish: never a
//! cliff, deep water, a wall or the mouth of a cave. It turns into that way no faster than its mass
//! allows, keeps it between two thoughts, and gets itself out when it makes no progress (see [`stuck`]).
//! Far from every robot it thinks less often and probes less (see [`level`]).

pub mod crowd;
pub mod guide;
pub mod level;
pub mod probe;
#[cfg(test)]
mod rig;
pub mod ring;
pub mod stand;
pub mod stuck;
#[cfg(test)]
mod tests_cliff;
#[cfg(test)]
mod tests_cost;
#[cfg(test)]
mod tests_flee;
#[cfg(test)]
mod tests_house;
#[cfg(test)]
mod tests_jitter;
#[cfg(test)]
mod tests_rock;
#[cfg(test)]
mod tests_stand;
#[cfg(test)]
mod tests_stuck;
#[cfg(test)]
mod tests_whisk;
pub mod tune;
pub mod whisk;

use bevy::math::{Vec2, Vec3Swizzles};

use self::crowd::{Disc, Girth, crowd, whiskers};
use self::probe::{Feet, terrain};
use self::ring::{HARD, Ring, SLOTS, slot};
use self::stuck::Stuck;
use self::tune::{ASTRAY, FACE, KEEN_LEAST, MOVING, PATIENCE, RETHINK, SOFT, TOGETHER, TURN_SLOW};

/// Share of its speed an animal creeps at while it turns on the spot, so its body turns with its way.
const PIVOT: f32 = 0.08;

/// What one animal remembers of the ways around it, from one thought to the next.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Mind {
    /// Unit way it goes now, `(x, z)` in its frame; zero before it ever moved.
    pub heading: Vec2,
    /// Unit way it chose at its last thought; zero when no way was open.
    pub choice: Vec2,
    /// Unit way it wished to go at its last thought.
    pub wish: Vec2,
    /// How dangerous each way was at its last thought.
    pub danger: [f32; SLOTS],
    /// Free metres along each way as its whiskers last felt them, infinite where nothing stands.
    pub solid: [f32; SLOTS],
    /// Seconds since its last thought.
    pub since: f32,
    /// Seconds since its whiskers were last cast.
    pub felt: f32,
    /// Its watch over its own progress.
    pub stuck: Stuck,
    /// Side it tries first when stuck, 1 or -1.
    pub side: f32,
    /// Heights of the ground it has read so far, wrapping: what its thinking costs.
    pub probes: u32,
    /// How much it wanted the way it chose, from 0 to 1: it goes slower on a way it wants less.
    pub keen: f32,
    /// Seconds it has gone a way far off its wish: after [`tune::PATIENCE`] it gives the goal up.
    pub astray: f32,
}

/// Where an animal wishes to go.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Wish {
    /// Flat velocity it wishes, `(x, z)` in metres per second.
    pub velocity: Vec2,
    /// Flat place it goes to, so the body that stands there is not in its way.
    pub goal: Vec2,
    /// Unit way to what it flees, when it flees.
    pub flee: Option<Vec2>,
    /// Unit way to its place in its herd, zero when it has none.
    pub herd: Vec2,
}

/// What stands around an animal this frame and how its body turns.
pub struct Around<'a> {
    /// The bodies and holes near it, in its frame.
    pub discs: &'a [Disc],
    /// The room its body takes and how far it looks.
    pub girth: Girth,
    /// Unit way its body faces now.
    pub facing: Vec2,
    /// Radians per second it turns its way at.
    pub turn: f32,
    /// Seconds between two of its thoughts.
    pub every: f32,
    /// Seconds of this frame.
    pub dt: f32,
}

impl Default for Mind {
    fn default() -> Self {
        Self {
            heading: Vec2::ZERO,
            choice: Vec2::ZERO,
            wish: Vec2::ZERO,
            danger: [0.0; SLOTS],
            solid: [f32::INFINITY; SLOTS],
            since: 0.0,
            felt: 0.0,
            stuck: Stuck::default(),
            side: 1.0,
            probes: 0,
            keen: 1.0,
            astray: 0.0,
        }
    }
}

/// Returns the unit way `from` turned towards the unit way `to` by at most `most` radians.
fn turned(from: Vec2, to: Vec2, most: f32) -> Vec2 {
    if from == Vec2::ZERO {
        return to;
    }
    let angle = from.perp_dot(to).atan2(from.dot(to)).clamp(-most, most);
    let (sin, cos) = angle.sin_cos();
    Vec2::new(cos * from.x - sin * from.y, sin * from.x + cos * from.y).normalize_or(to)
}

impl Mind {
    /// Returns the mind of the individual of `seed`: its first thought and the first cast of its
    /// whiskers fall on its own frames, so a herd spawned together never thinks on one frame.
    pub fn new(seed: u64) -> Self {
        let share = (seed % 251) as f32 / 251.0;
        Self {
            since: share * tune::THINK_FAR,
            felt: share * tune::WHISK_MID,
            side: if seed & 1 == 0 { 1.0 } else { -1.0 },
            ..Self::default()
        }
    }

    /// Returns true while it rests from a goal it gave up after being stuck.
    pub fn resting(&self) -> bool {
        self.stuck.resting()
    }

    /// Thinks: weighs every way around it for the unit way `aim` it tries now and keeps the best open
    /// one, or none.
    fn think(&mut self, aim: Vec2, wish: &Wish, feet: &Feet, around: &Around) {
        let mut ring = Ring::default();
        ring.seek(aim, 1.0);
        if let Some(threat) = wish.flee {
            ring.shun(threat, FACE, SOFT);
            ring.seek(wish.herd, TOGETHER * wish.herd.length());
        }
        self.probes = self.probes.wrapping_add(terrain(&mut ring, feet));
        whiskers(&mut ring, &self.solid, &around.girth);
        crowd(
            &mut ring,
            (feet.at.xz(), wish.goal),
            &around.girth,
            around.discs,
        );
        self.danger = ring.danger;
        self.choice = ring.pick(self.heading).unwrap_or(Vec2::ZERO);
        self.keen = ring.interest[slot(self.choice)].clamp(KEEN_LEAST, 1.0);
        (self.wish, self.since) = (aim, 0.0);
    }

    /// Turns its way towards the one it chose and returns its flat velocity at `speed`: slower while
    /// it turns, a creep while it turns on the spot, and nothing while the way it faces is closed.
    fn go(&mut self, speed: f32, around: &Around) -> Vec2 {
        if self.choice == Vec2::ZERO {
            return Vec2::ZERO;
        }
        self.heading = turned(self.heading, self.choice, around.turn * around.dt);
        if self.danger[slot(self.heading)] >= HARD {
            return Vec2::ZERO;
        }
        let along = self.heading.dot(self.choice);
        let share = if along > 0.0 {
            TURN_SLOW + (1.0 - TURN_SLOW) * along
        } else {
            PIVOT
        };
        self.heading * speed * share * self.keen
    }

    /// Counts the seconds it goes a way more than [`ASTRAY`] off the unit way `aim` it tries, and gives
    /// its goal up for a while after [`PATIENCE`] of them: it does not pace a shore or an edge for ever
    /// for a place it cannot reach.
    fn tire(&mut self, aim: Vec2, dt: f32) {
        let off = self.choice != Vec2::ZERO && self.choice.dot(aim) < ASTRAY;
        self.astray = if off { self.astray + dt } else { 0.0 };
        if self.astray > PATIENCE {
            self.astray = 0.0;
            self.stuck.give_up();
        }
    }

    /// Returns the flat velocity the animal really takes for `wish`, over the ground of `feet`, among
    /// what stands `around` it. A wish under [`MOVING`] is no goal and passes as it is.
    pub fn steer(&mut self, wish: &Wish, feet: &Feet, around: &Around) -> Vec2 {
        let speed = wish.velocity.length();
        self.since += around.dt;
        if speed < MOVING {
            self.stuck.idle(feet.at.xz());
            self.heading = around.facing;
            return wish.velocity;
        }
        let fresh = self.stuck.watch(feet.at.xz(), speed, around.dt);
        let Some(aim) = self.stuck.bend(wish.velocity / speed, self.side) else {
            return Vec2::ZERO;
        };
        if fresh || self.since >= around.every || aim.dot(self.wish) < RETHINK {
            self.think(aim, wish, feet, around);
        }
        if wish.flee.is_none() {
            self.tire(aim, around.dt);
        }
        self.go(speed, around)
    }
}
