//! The profile of the cap of a fungus by its age, in shares of its radius: a crown that rounds down to a
//! rim rolled under on a young cap and flared on an old one, and the underside back in to the stem; and
//! the wobble that keeps every rim off a true circle.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use bevy::prelude::*;

use super::lathe::Part;
use super::tune::{CURL, DOME, DROOP, GILL_INNER, RINGS, ROLL, WOBBLE};
use crate::universe::hash::Rng;

/// The shape of a cap of one age, in shares of its radius.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Profile {
    /// Height of the crown over the top of the stem.
    pub dome: f32,
    /// How sharply the crown rounds down to the rim: higher is flatter on top.
    power: f32,
    /// How far the rim droops under the top of the stem.
    droop: f32,
    /// Radius of the roll of the rim.
    roll: f32,
    /// Radians the roll turns past straight down: in under a young cap, out from an old one.
    curl: f32,
}

impl Profile {
    /// Returns the profile of a cap of `age`, from 0 a closed button to 1 an old flat cap.
    pub fn of(age: f32) -> Self {
        let age = age.clamp(0.0, 1.0);
        Self {
            dome: DOME.0 + (DOME.1 - DOME.0) * age,
            power: 1.8 + age,
            droop: DROOP * (1.0 - age) + 0.02,
            roll: ROLL * (1.2 - 0.6 * age),
            curl: CURL.0 - (CURL.0 + CURL.1) * age,
        }
    }

    /// Returns the point of the upper face a share `s` of the way from the crown to where the roll
    /// starts, as (out, up).
    pub fn top(&self, s: f32) -> Vec2 {
        let reach = 1.0 - self.roll;
        let up = self.dome * (1.0 - s.powf(self.power)) - self.droop * s.powi(4);
        Vec2::new(reach * s, up)
    }

    /// Returns the centre of the roll of the rim, and the angles it turns from and to.
    fn edge(&self) -> (Vec2, f32, f32) {
        let fall = self.dome * self.power + 4.0 * self.droop;
        let out = Vec2::new(fall / (1.0 - self.roll), 1.0).normalize();
        let centre = self.top(1.0) - out * self.roll;
        (centre, out.y.atan2(out.x), -FRAC_PI_2 - self.curl)
    }

    /// Returns the point of the underside a share `t` of the way from the stem out to the roll.
    pub fn under(&self, t: f32) -> Vec2 {
        let (centre, _, to) = self.edge();
        let end = centre + Vec2::from_angle(to) * self.roll;
        let start = Vec2::new(GILL_INNER, -0.03);
        start.lerp(end, t) + Vec2::Y * (0.04 * (PI * t).sin())
    }

    /// Returns the whole profile from the stem out under the cap, round the roll and in over the
    /// crown, each point with its part, short of the crown itself.
    pub fn line(&self) -> Vec<(Vec2, Part)> {
        let (centre, from, to) = self.edge();
        let (tops, rolls, unders) = RINGS;
        let under = (0..unders).map(|k| (self.under(k as f32 / unders as f32), Part::Gill));
        let roll = (0..rolls).map(|k| {
            let a = to + (from - to) * k as f32 / rolls as f32;
            (centre + Vec2::from_angle(a) * self.roll, Part::Cap)
        });
        let top = (0..tops).map(|k| (self.top(1.0 - k as f32 / tops as f32), Part::Cap));
        under.chain(roll).chain(top).collect()
    }
}

/// How the rim of one cap strays from a circle: three lobes out and a wave up, drawn from its seed.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Wobble {
    /// The share each lobe swells by, and its phase in turns.
    lobes: [(f32, f32); 3],
    /// How many waves run round the rim, its height as a share of the radius, and its phase.
    wave: (f32, f32, f32),
}

impl Wobble {
    /// Returns the wobble drawn from `seed`.
    pub fn of(seed: u64) -> Self {
        let mut rng = Rng::new(seed);
        let mut unit = || rng.unit() as f32;
        let lobes = [0.5, 0.3, 0.2].map(|share| (WOBBLE.0 * share * unit(), unit()));
        Self {
            lobes,
            wave: ((4.0 + 4.0 * unit()).floor(), WOBBLE.1 * unit(), unit()),
        }
    }

    /// Returns the factor on the radius at the turn `share`.
    pub fn out(&self, share: f32) -> f32 {
        let lobe = |(k, (size, phase)): (usize, &(f32, f32))| {
            size * (TAU * ((k + 2) as f32 * share + phase)).sin()
        };
        1.0 + self.lobes.iter().enumerate().map(lobe).sum::<f32>()
    }

    /// Returns how far the rim rises at the turn `share`, as a share of the radius, `reach` out from
    /// the stem as a share of the radius: none at the crown, all of it at the rim.
    pub fn lift(&self, share: f32, reach: f32) -> f32 {
        let (count, height, phase) = self.wave;
        height * reach.clamp(0.0, 1.0).powi(2) * (TAU * (count * share + phase)).sin()
    }
}
