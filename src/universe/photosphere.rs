//! The light of a star's surface: how much of it reaches a point of its system, how bright its
//! disc is, and how that brightness falls toward the rim of the disc.
//!
//! The illuminance at `d` metres is the bolometric flux `L / (4 pi d^2)` times the luminous
//! efficacy of the spectrum (see [`super::spectrum`]). For the Sun at 1 AU that is 1,361 W/m2
//! times 92 lm/W, 125,000 lux, against the 128,000 measured above the air (the real Sun is not a
//! black body; https://en.wikipedia.org/wiki/Sunlight#Measurement). The surface luminance is the
//! exitance `sigma T^4` times the efficacy over pi: 1.8e9 cd/m2 for the Sun, which seen through
//! the air at noon is the 1.6e9 cd/m2 usually quoted.
//!
//! The disc is darker toward its rim, where the eye sees higher and cooler gas. The quadratic law
//! `I(mu) / I(1) = 1 - a (1 - mu) - b (1 - mu)^2`, `mu` the cosine of the angle between the line
//! of sight and the normal of the surface, takes its coefficients in the Johnson V band at
//! `log g = 4.5` from Diaz-Cordoves, Claret and Gimenez (1995, A&AS 110, 329, table 2,
//! https://home.iaa.csic.es/~claret/limbdarkening/visible/1995/table2), read between the rows.

use std::f64::consts::PI;

use super::spec::StarSpec;
use super::spectrum::{STEFAN, efficacy};
use super::units::{AU, STARLIGHT, SUN_TEMPERATURE};

/// The quadratic limb darkening coefficients `(a, b)` in the V band at `log g = 4.5`, by the
/// effective temperature in kelvin. A star cooler or hotter than the table takes its end row.
const LIMB: [(f64, f64, f64); 11] = [
    (3_500.0, 0.436, 0.331),
    (4_000.0, 0.640, 0.123),
    (4_500.0, 0.848, -0.049),
    (5_000.0, 0.711, 0.079),
    (5_750.0, 0.504, 0.235),
    (6_500.0, 0.379, 0.306),
    (7_500.0, 0.299, 0.347),
    (10_000.0, 0.243, 0.330),
    (15_000.0, 0.155, 0.284),
    (25_000.0, 0.109, 0.253),
    (40_000.0, 0.037, 0.255),
];

/// Returns the illuminance a star gives a surface facing it `distance` metres from its centre,
/// in open space: the flux times the luminous efficacy of its light. A point inside the star
/// is taken on its surface. Unit: lux.
pub fn illuminance(star: &StarSpec, distance: f64) -> f64 {
    let away = distance.max(star.radius) / AU;
    star.luminosity * STARLIGHT / (away * away) * efficacy(star.temperature)
}

/// Returns the illuminance of the Sun at one astronomical unit, as [`illuminance`] works it out
/// for a star of its temperature: about 125,000 lux. Unit: lux.
pub fn sun_illuminance() -> f64 {
    STARLIGHT * efficacy(SUN_TEMPERATURE)
}

/// Returns the mean luminance of the disc of a star whose surface is at `kelvin`: its exitance
/// over pi, weighed by the eye. The same at any distance. Unit: cd/m2.
pub fn luminance(kelvin: f64) -> f64 {
    STEFAN * kelvin.powi(4) * efficacy(kelvin) / PI
}

/// Returns the quadratic limb darkening coefficients `(a, b)` of a star whose surface is at
/// `kelvin`, read between the rows of the table.
pub fn limb(kelvin: f64) -> (f64, f64) {
    let first = LIMB[0];
    let last = LIMB[LIMB.len() - 1];
    if kelvin <= first.0 {
        return (first.1, first.2);
    }
    let Some(pair) = LIMB.windows(2).find(|pair| kelvin <= pair[1].0) else {
        return (last.1, last.2);
    };
    let (low, high) = (pair[0], pair[1]);
    let t = (kelvin - low.0) / (high.0 - low.0);
    (low.1 + (high.1 - low.1) * t, low.2 + (high.2 - low.2) * t)
}

/// Returns the brightness of the disc where its surface is seen at the cosine `mu`, against its
/// centre, under the limb darkening `(a, b)`: 1 at the centre, `1 - a - b` at the rim.
pub fn darkening(mu: f64, (a, b): (f64, f64)) -> f64 {
    let off = 1.0 - mu.clamp(0.0, 1.0);
    1.0 - a * off - b * off * off
}

/// Returns the brightness of the centre of the disc against its mean under the limb darkening
/// `(a, b)`: the mean over the disc is `1 - a / 3 - b / 6` of the centre.
pub fn centre(limb: (f64, f64)) -> f64 {
    1.0 / (1.0 - limb.0 / 3.0 - limb.1 / 6.0)
}
