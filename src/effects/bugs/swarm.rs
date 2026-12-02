//! One group of small life: its members, kept in the frame of its home with +Y up, and how they
//! move. A member follows a seeded orbit around the centre of its group, keeps to the mean velocity
//! of the group, jitters, drifts with the wind and flees a robot that comes close: cohesion and
//! alignment of boids, with the orbits standing in for separation.

use std::f32::consts::TAU;

use bevy::math::DVec3;
use bevy::prelude::*;

use super::habit::Habit;
use super::tune::{ALIGN, DAMP, DRIFT, FLEE, LAMP_RING, MEMBERS, SCATTER};
use crate::universe::hash::{Rng, child};

/// Pull per second squared towards its goal of a flying member, and of a walking one.
const SPRING: (f32, f32) = (4.0, 2.0);

/// One group of small life, held by one slot of the pool.
#[derive(Component, Debug, Clone)]
pub struct Swarm {
    /// Identity of the group, 0 for a free slot.
    pub key: u64,
    /// What it does.
    pub habit: Habit,
    /// Members drawn, at most [`MEMBERS`].
    pub count: usize,
    /// Its home on the ground or the water, in the frame of the planet, in metres.
    pub home: DVec3,
    /// Rise of the ground per metre along the x and z of the frame of the home.
    pub slope: Vec2,
    /// Height in metres of its centre over the ground.
    pub lift: f32,
    /// How far it has faded in, from 0 to 1.
    pub fade: f32,
    /// True while it fades out.
    pub leaving: bool,
    /// Linear RGB colour of its members.
    pub colour: [f32; 3],
    /// Length in metres of one member.
    pub size: f32,
    /// Where each member is, in the frame of the home.
    pub at: [Vec3; MEMBERS],
    /// Velocity of each member in metres per second.
    pub vel: [Vec3; MEMBERS],
}

impl Default for Swarm {
    /// A free slot.
    fn default() -> Self {
        Self::start(
            0,
            Habit::Cloud,
            (DVec3::ZERO, Vec2::ZERO),
            ([0.0; 3], 0.0),
            0.0,
        )
    }
}

/// What the members of a group answer to this frame, in the frame of its home.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Pull {
    /// Where the centre of the group is.
    pub centre: Vec3,
    /// The wind, in metres per second.
    pub wind: Vec3,
    /// Where the robot is, when it is near.
    pub robot: Option<Vec3>,
    /// A lamp or a flower the members gather at instead of the centre.
    pub goal: Option<Vec3>,
    /// Seconds of the shared clock.
    pub time: f32,
    /// Seconds of this step.
    pub dt: f32,
}

impl Swarm {
    /// Returns the group `key` of `habit` at `home` on ground of `slope`, with the colour and the
    /// scale of its look, its members on their orbits at `time`. The key seeds everything.
    pub fn start(
        key: u64,
        habit: Habit,
        (home, slope): (DVec3, Vec2),
        look: ([f32; 3], f32),
        time: f32,
    ) -> Self {
        let shape = habit.shape();
        let mut rng = Rng::new(child(key, 0x5741));
        let span = u32::from(shape.members.1.saturating_sub(shape.members.0)) + 1;
        let count = (usize::from(shape.members.0) + rng.below(span) as usize).min(MEMBERS);
        let lift = rng.range(f64::from(shape.lift.0), f64::from(shape.lift.1)) as f32;
        let mut swarm = Self {
            key,
            habit,
            count,
            home,
            slope,
            lift,
            fade: 0.0,
            leaving: false,
            colour: look.0,
            size: shape.size * look.1,
            at: [Vec3::ZERO; MEMBERS],
            vel: [Vec3::ZERO; MEMBERS],
        };
        let centre = swarm.centre(time);
        let placed = |i: usize| match i < count {
            true => centre + swarm.orbit(i, time),
            false => Vec3::ZERO,
        };
        let at = std::array::from_fn(placed);
        swarm.at = at;
        swarm
    }

    /// Returns where the centre of the group is at `time` of the shared clock: over its home at its
    /// lift, wandering on seeded slow waves, so every player sees it at the same place.
    pub fn centre(&self, time: f32) -> Vec3 {
        let shape = self.habit.shape();
        let mut rng = Rng::new(child(self.key, 0xCE17));
        let (a, b) = (rng.range(0.0, 6.3) as f32, rng.range(0.0, 6.3) as f32);
        let x = shape.wander * (0.13 * time + a).sin();
        let z = shape.wander * (0.11 * time + b).cos();
        let bob = 0.2 * self.lift * (0.7 * time + a).sin();
        Vec3::new(x, self.slope.x * x + self.slope.y * z + self.lift + bob, z)
    }

    /// Returns the place of member `i` around the centre at `time`: on its own seeded orbit, flat on
    /// the ground for walkers and skaters.
    fn orbit(&self, i: usize, time: f32) -> Vec3 {
        let shape = self.habit.shape();
        let mut rng = Rng::new(child(self.key, i as u64));
        let phase = rng.range(0.0, 6.3) as f32;
        let rate = rng.range(0.3, 1.2) as f32;
        let ring = shape.spread * rng.range(0.3, 1.0) as f32;
        let rise = match self.habit.grounded() {
            true => 0.0,
            false => shape.spread * rng.range(-0.25, 0.25) as f32,
        };
        let turn = phase + rate * time;
        Vec3::new(ring * turn.cos(), rise, ring * turn.sin())
    }

    /// Returns the restless push of member `i` at `time`, of unit size: three seeded fast waves.
    fn jitter(&self, i: usize, time: f32) -> Vec3 {
        let mut rng = Rng::new(child(self.key ^ 0x717, i as u64));
        let mut wave = || (rng.range(3.0, 9.0) as f32 * time + rng.range(0.0, 6.3) as f32).sin();
        Vec3::new(wave(), 0.5 * wave(), wave())
    }

    /// Moves every member one step under `pull`.
    pub fn step(&mut self, pull: &Pull) {
        let n = self.count.min(MEMBERS);
        let mean = self.vel[..n].iter().copied().sum::<Vec3>() / n.max(1) as f32;
        for i in 0..n {
            self.member(i, mean, pull);
        }
    }

    /// Moves member `i` one step under `pull`, the group moving at `mean`.
    fn member(&mut self, i: usize, mean: Vec3, pull: &Pull) {
        let shape = self.habit.shape();
        let flies = self.habit.flies();
        let (at, vel) = (self.at[i], self.vel[i]);
        let ring = pull.goal.map_or(1.0, |_| LAMP_RING / shape.spread);
        let goal = pull.goal.unwrap_or(pull.centre) + self.orbit(i, pull.time) * ring;
        let spring = if flies { SPRING.0 } else { SPRING.1 };
        let off = pull.robot.map_or(Vec3::splat(SCATTER), |robot| at - robot);
        let fright = (1.0 - off.length() / SCATTER).max(0.0);
        let away = off.normalize_or(Vec3::X) + Vec3::Y * 0.3 * f32::from(u8::from(flies));
        let push = (goal - at) * spring + (mean - vel) * ALIGN - vel * DAMP
            + self.jitter(i, pull.time) * shape.jitter
            + away * FLEE * fright;
        let most = shape.speed * (4.0 + 8.0 * fright.min(1.0).ceil());
        let vel = (vel + push * pull.dt).clamp_length_max(most);
        let drift = pull.wind * DRIFT * f32::from(u8::from(flies));
        let mut at = at + (vel + drift) * pull.dt;
        let floor = self.slope.x * at.x + self.slope.y * at.z;
        at.y = if flies { at.y.max(floor + 0.05) } else { floor };
        let leash = shape.spread * 4.0 + 4.0;
        let base = pull.goal.unwrap_or(pull.centre);
        self.at[i] = base + (at - base).clamp_length_max(leash);
        self.vel[i] = if flies { vel } else { vel.with_y(0.0) };
    }
}

#[cfg(test)]
#[path = "tests_swarm.rs"]
mod tests;
