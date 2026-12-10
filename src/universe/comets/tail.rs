//! A comet's activity and its two tails, as pure functions of the comet and the time.

use bevy::math::DVec3;

use super::super::units::AU;
use super::Comet;
use super::tune::{DUST_STEPS, ION_LIFE, REACH_CAP, WAKE, WIND};

/// Returns the pull in metres per second squared at `at` metres from a star of gravitational
/// parameter `mu`, with a share `beta` of it cancelled by light.
fn pull(at: DVec3, mu: f64, beta: f64) -> DVec3 {
    let r = at.length();
    -(1.0 - beta) * mu / (r * r * r) * at
}

/// Returns the place and velocity after one Runge-Kutta step of `h` seconds under [`pull`].
fn step((at, speed): (DVec3, DVec3), h: f64, mu: f64, beta: f64) -> (DVec3, DVec3) {
    let k1 = (speed, pull(at, mu, beta));
    let k2 = (speed + 0.5 * h * k1.1, pull(at + 0.5 * h * k1.0, mu, beta));
    let k3 = (speed + 0.5 * h * k2.1, pull(at + 0.5 * h * k2.0, mu, beta));
    let k4 = (speed + h * k3.1, pull(at + h * k3.0, mu, beta));
    let mix = |a: DVec3, b: DVec3, c: DVec3, d: DVec3| h / 6.0 * (a + 2.0 * b + 2.0 * c + d);
    (
        at + mix(k1.0, k2.0, k3.0, k4.0),
        speed + mix(k1.1, k2.1, k3.1, k4.1),
    )
}

impl Comet {
    /// Returns its distance in metres from the star inside which it is active: [`WAKE`] AU times
    /// the square root of the luminosity, where water ice starts to sublimate.
    pub fn wake(&self) -> f64 {
        WAKE * AU * self.luminosity.sqrt()
    }

    /// Returns how strongly it outgasses at `time` seconds, 0 when asleep and 1 at the distance
    /// where a star of one Sun gives 1 AU of light.
    ///
    /// Sublimation follows the light it gets, which falls as the square of the distance, and
    /// starts at [`Comet::wake`]: `((w / r)^2 - 1) / ((w / r1)^2 - 1)`.
    pub fn activity(&self, time: f64) -> f64 {
        let (wake, r) = (self.wake(), self.orbit.position(time).length());
        let one = AU * self.luminosity.sqrt();
        let rise = |d: f64| (wake / d).powi(2) - 1.0;
        (rise(r) / rise(one)).max(0.0)
    }

    /// Returns the unit direction of its ion tail at `time` seconds: exactly away from the star,
    /// since the stellar wind pushes every ion straight out.
    pub fn ion_tail(&self, time: f64) -> DVec3 {
        self.orbit.position(time).normalize()
    }

    /// Returns how far its tails reach at `time` seconds, as a share of their full length: the
    /// square root of its activity up to [`REACH_CAP`], so a tail grows fast at first, is full at
    /// 1 AU of light, and is 0 while the comet sleeps.
    pub fn reach(&self, time: f64) -> f64 {
        self.activity(time).clamp(0.0, REACH_CAP).sqrt()
    }

    /// Returns the length of its ion tail in metres at `time` seconds: how far the wind carries
    /// an ion in [`ION_LIFE`], times [`Comet::reach`].
    pub fn ion_length(&self, time: f64) -> f64 {
        WIND * ION_LIFE * self.reach(time)
    }

    /// Returns where a dust grain left the nucleus `age` seconds before `time` is at `time`, in
    /// metres from the nucleus, for a grain whose light cancels a share `beta` of the star's
    /// pull.
    ///
    /// The grain leaves with the comet's own velocity. Light pushes it out of the comet's path,
    /// and on its wider, slower path it falls behind: grains of one size released over the last
    /// weeks trace the curved dust tail (a syndyne). Its flight is stepped with [`DUST_STEPS`]
    /// Runge-Kutta steps, which holds for the orbits light opens too.
    pub fn dust(&self, time: f64, age: f64, beta: f64) -> DVec3 {
        let h = age / f64::from(DUST_STEPS);
        let start = self.orbit.state(time - age);
        let fly = |state: (DVec3, DVec3), _: u32| step(state, h, self.mu, beta);
        let (at, _) = (0..DUST_STEPS).fold(start, fly);
        at - self.orbit.position(time)
    }
}
