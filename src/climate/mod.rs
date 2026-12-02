//! Climate: what the planet record means at one place and season, as a pure field.
//!
//! Nothing is stored or simulated: every value is a function of the planet, the place and the
//! season, cheap enough to sample for every vertex and every prop. Tables and rules follow
//! davudk, procedural-world-generation,
//! <https://github.com/davudk/procedural-world-generation/blob/main/docs/research/03-climate-biomes.md>.

mod bands;
mod biome;
mod fair;
mod heat;
mod rain;
mod season;

#[cfg(test)]
mod tests;
#[cfg(test)]
mod tests_air;
#[cfg(test)]
mod tests_biome;
#[cfg(all(test, target_os = "linux"))]
mod tests_cost;
#[cfg(test)]
mod tests_terms;

use bevy::math::{DVec3, Vec2, Vec3};

use crate::universe::PlanetSpec;

pub use biome::{SNOW_LINE, biome, shares, snow};
pub use fair::Fair;
pub use heat::{Terms, terms};
pub use season::season;

/// The season of the annual mean, when the tilt warms neither hemisphere: what the ground is shaped by.
pub const MEAN_SEASON: f32 = 0.25;

/// The planet as the climate sees it: its record and the parts of its spec that shape weather.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Setting {
    /// Mean surface temperature in kelvin.
    pub temperature: f32,
    /// Air pressure at sea level, the home planet having 1.
    pub pressure: f32,
    /// Share of the surface under the liquid, from 0 to 1.
    pub ocean: f32,
    /// Angle between the spin axis and the axis of the orbit, in radians.
    pub tilt: f32,
    /// Seconds for one turn against the stars, the same way round as the orbit.
    pub day_seconds: f32,
    /// Surface gravity in metres per second squared.
    pub gravity: f32,
    /// Sea level radius in metres.
    pub radius: f32,
    /// Seed the small variations of the climate are drawn from.
    pub seed: u64,
    /// For a tidally locked body, the unit direction in its frame that always faces what it
    /// goes round, its planet for a moon and its star for a planet: the centre of its warm side.
    /// Nothing for a body that turns freely.
    pub near: Option<Vec3>,
}

impl Setting {
    /// Returns the setting of a planet or moon.
    ///
    /// A locked body turns once per orbit, the same way round, so in its own frame what it goes
    /// round stays at `(-cos phase, 0, sin phase)`, `phase` being its angle on its orbit at time 0.
    pub fn of(spec: &PlanetSpec) -> Self {
        let phase = spec.orbit_phase as f32;
        let locked = spec.locked();
        Self {
            temperature: spec.record.temperature as f32,
            pressure: spec.record.pressure as f32,
            ocean: spec.record.ocean as f32,
            tilt: spec.record.tilt as f32,
            day_seconds: spec.day_seconds as f32,
            gravity: spec.gravity as f32,
            radius: spec.radius as f32,
            seed: spec.seed,
            near: locked.then(|| Vec3::new(-phase.cos(), 0.0, phase.sin())),
        }
    }
}

/// One place on the planet.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Spot {
    /// Unit direction from the planet centre, in the planet frame: +Y is the spin axis.
    pub dir: DVec3,
    /// Height in metres above the liquid surface, or above the datum on a dry world.
    pub altitude: f32,
    /// How far inland the place is, from about -1 out at sea to about 1 deep inland.
    pub inland: f32,
    /// Rise of the ground towards the east and towards the north, as slopes.
    pub slope: Vec2,
}

/// The climate at one place and season.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Climate {
    /// Air temperature in kelvin.
    pub temperature: f32,
    /// Wetness from 0 (no rain at all) upward; 1 is the wetness of the home planet's coasts.
    pub moisture: f32,
    /// Prevailing wind in metres per second, towards the east and towards the north.
    pub wind: Vec2,
}

/// Returns the climate at `spot` on the planet of `setting` when it is `season` of the way
/// round its orbit, from 0 to 1.
///
/// The latitude is read from the spin axis and warped by up to 3 degrees of slow noise; the
/// wind bands follow it, the wetness follows the wind and the belts, and the temperature the
/// latitude, the season and the height. See the `heat`, `bands` and `rain` modules.
pub fn at(setting: &Setting, spot: &Spot, season: f32) -> Climate {
    let lat = heat::latitude(setting, spot.dir.as_vec3());
    let wind = bands::wind(setting, lat);
    Climate {
        temperature: heat::temperature(setting, spot, lat, season),
        moisture: rain::moisture(setting, spot, lat, wind),
        wind,
    }
}
