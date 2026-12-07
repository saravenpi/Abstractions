//! Comets: a few icy bodies per system on long eccentric orbits, which wake near the star.
//!
//! Each comet is a Kepler orbit drawn from the star seed. Inside about 3 AU (scaled with the
//! star's light) its ice sublimates: it grows a coma, an ion tail the stellar wind blows straight
//! out, and a dust tail that light pushes out and that curves back along the orbit. Activity and
//! both tails are pure functions of the comet and the time, see [`Comet::activity`],
//! [`Comet::ion_tail`] and [`Comet::dust`].

mod tail;
pub mod tune;

#[cfg(test)]
mod tests_tails;

use std::f64::consts::TAU;

use super::hash::{self, Rng};
use super::kepler::{self, Kepler};
use super::record::PlanetClass;
use super::spec::SystemSpec;
use super::units::AU;
use super::volatiles::FROST;
use super::{StarId, Universe};
use tune::{
    COMETS, FAMILY_APHELION, FAMILY_SHARE, FAMILY_TILT, LONG_APHELION, NUCLEUS, PERIHELION,
};

/// Child of the star seed the comet draws come from.
const COMET_STREAM: u64 = 0xC0E7;

/// One comet of a system.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Comet {
    /// The star it orbits.
    pub star: StarId,
    /// Its rank among the comets of the star.
    pub index: u32,
    /// Its orbit.
    pub orbit: Kepler,
    /// Radius of its nucleus in metres.
    pub radius: f64,
    /// Luminosity of its star in Suns, which sets where it wakes.
    pub luminosity: f64,
    /// Gravitational parameter of its star in cubic metres per second squared.
    pub mu: f64,
}

/// Returns the perihelion and aphelion in metres of a comet of `system` drawn from `rng`: a
/// Jupiter-family comet turns back near the innermost giant, a Halley-type one far out.
fn reach(system: &SystemSpec, snow: f64, family: bool, rng: &mut Rng) -> (f64, f64) {
    let light = system.star.luminosity.sqrt() * AU;
    let closest = light * PERIHELION.0 * (PERIHELION.1 / PERIHELION.0).powf(rng.unit());
    let giant = system
        .planets
        .iter()
        .find(|p| p.record.class == PlanetClass::GasGiant);
    let home = giant.map_or(snow, |g| g.orbit_radius);
    let far = match family {
        true => home * rng.range(FAMILY_APHELION.0, FAMILY_APHELION.1),
        false => snow * rng.range(LONG_APHELION.0, LONG_APHELION.1),
    };
    (closest, far.max(2.0 * closest))
}

/// Returns comet `index` of `system` drawn from `rng`.
fn comet(system: &SystemSpec, index: u32, rng: &mut Rng) -> Comet {
    let star = &system.star;
    let snow = AU * (star.luminosity / FROST).sqrt();
    let family = rng.unit() < FAMILY_SHARE;
    let (closest, far) = reach(system, snow, family, rng);
    let axis = 0.5 * (closest + far);
    let tilt = match family {
        true => FAMILY_TILT * (-2.0 * (1.0 - rng.unit()).ln()).sqrt(),
        false => (1.0 - 2.0 * rng.unit()).acos(),
    };
    let orbit = Kepler {
        axis,
        eccentricity: (far - closest) / (far + closest),
        inclination: tilt.min(std::f64::consts::PI),
        node: rng.range(0.0, TAU),
        periapsis: rng.range(0.0, TAU),
        anomaly: rng.range(0.0, TAU),
        motion: kepler::motion(star.mu(), axis),
    };
    Comet {
        star: star.id,
        index,
        orbit,
        radius: NUCLEUS.0 * (NUCLEUS.1 / NUCLEUS.0).powf(rng.unit()),
        luminosity: star.luminosity,
        mu: star.mu(),
    }
}

/// Returns the comets of `system`, between [`COMETS`] in number.
pub fn of(system: &SystemSpec) -> Vec<Comet> {
    let seed = hash::child(system.star.seed, COMET_STREAM);
    let count = COMETS.0 + Rng::new(seed).below(COMETS.1 - COMETS.0 + 1);
    let draw = |index: u32| {
        let mut own = Rng::new(hash::child(seed, u64::from(index) + 1));
        comet(system, index, &mut own)
    };
    (0..count).map(draw).collect()
}

impl Universe {
    /// Returns the comets of the system of `star`, or of the home system when that star does not
    /// exist.
    pub fn comets(&self, star: StarId) -> Vec<Comet> {
        of(&self.system(star))
    }
}
