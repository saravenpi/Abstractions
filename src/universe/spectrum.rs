//! The colour and the luminous efficacy of the light of a star from its temperature alone: the
//! spectrum of a black body (Planck's law) weighed by the CIE 1931 colour matching functions of
//! the eye.
//!
//! The matching functions are the multi-lobe Gaussian fit of Wyman, Sloan and Shirley (2013,
//! https://jcgt.org/published/0002/02/01/), within a few percent of the tabulated 2 degree
//! observer. The spectrum is summed from 380 to 780 nm every 10 nm and turned into linear sRGB by
//! the matrix of IEC 61966-2-1 (https://en.wikipedia.org/wiki/SRGB). The luminous efficacy is
//! 683 lm/W times the share of the radiance the eye weighs, `683 * sum(B y) / (sigma T^4 / pi)`
//! (https://en.wikipedia.org/wiki/Luminous_efficacy): 92 lm/W for a black body of 5,772 K, 21 for
//! one of 3,000 K, whose light is mostly infrared. The sums are worked out once, on a table over
//! the logarithm of the temperature, and read between its rows.

use std::sync::LazyLock;

use bevy::math::{DVec3, Vec3};

use super::units::SPEED_OF_LIGHT;

/// Planck's constant. Unit: J s.
const PLANCK: f64 = 6.626_070_15e-34;

/// Boltzmann's constant. Unit: J/K.
const BOLTZMANN: f64 = 1.380_649e-23;

/// The Stefan-Boltzmann constant. Unit: W/(m2 K4).
pub const STEFAN: f64 = 5.670_374_419e-8;

/// Lumens per watt of light at 555 nm, where the eye is most sensitive, by the definition of the
/// candela. Unit: lm/W.
const PEAK_EFFICACY: f64 = 683.0;

/// First and last wavelength the spectrum is summed over, and the step between two. Unit: nm.
const BAND: (f64, f64, f64) = (380.0, 780.0, 10.0);

/// Coolest and hottest temperature of the table; a star outside is read at the nearest end.
/// Unit: kelvin.
const RANGE: (f64, f64) = (1_000.0, 60_000.0);

/// Rows of the table, evenly spaced over the logarithm of the temperature.
const ROWS: usize = 160;

/// One Gaussian lobe of a matching function: its weight, its centre in nm, and its width in nm
/// below and above the centre.
type Lobe = [f64; 4];

/// The lobes of the matching function x-bar.
const X_BAR: [Lobe; 3] = [
    [1.056, 599.8, 37.9, 31.0],
    [0.362, 442.0, 16.0, 26.7],
    [-0.065, 501.1, 20.4, 26.2],
];

/// The lobes of the matching function y-bar, the luminous efficiency of the eye.
const Y_BAR: [Lobe; 2] = [[0.821, 568.8, 46.9, 40.5], [0.286, 530.9, 16.3, 31.1]];

/// The lobes of the matching function z-bar.
const Z_BAR: [Lobe; 2] = [[1.217, 437.0, 11.8, 36.0], [0.681, 459.0, 26.0, 13.8]];

/// One row of the table: the linear sRGB colour of the light with a luminance of 1, and the
/// luminous efficacy in lm/W.
#[derive(Debug, Clone, Copy)]
struct Row {
    /// Linear sRGB colour of the light, its luminance 1.
    light: DVec3,
    /// Luminous efficacy. Unit: lm/W.
    efficacy: f64,
}

/// Returns the value of the matching function made of `lobes` at `nm` nanometres.
fn lobes(nm: f64, lobes: &[Lobe]) -> f64 {
    lobes
        .iter()
        .map(|[weight, centre, below, above]| {
            let t = (nm - centre) / if nm < *centre { below } else { above };
            weight * (-0.5 * t * t).exp()
        })
        .sum()
}

/// Returns the spectral radiance of a black body at `kelvin` at `nm` nanometres, by Planck's law.
/// Unit: W/(m2 sr m).
fn radiance(nm: f64, kelvin: f64) -> f64 {
    let metres = nm * 1.0e-9;
    let bend = PLANCK * SPEED_OF_LIGHT / (metres * BOLTZMANN * kelvin);
    2.0 * PLANCK * SPEED_OF_LIGHT * SPEED_OF_LIGHT / metres.powi(5) / bend.exp_m1()
}

impl Row {
    /// Sums the spectrum of a black body at `kelvin` against the matching functions.
    fn of(kelvin: f64) -> Self {
        let steps = ((BAND.1 - BAND.0) / BAND.2).round() as usize;
        let xyz = (0..=steps).fold(DVec3::ZERO, |sum, step| {
            let nm = BAND.0 + BAND.2 * step as f64;
            let bars = DVec3::new(lobes(nm, &X_BAR), lobes(nm, &Y_BAR), lobes(nm, &Z_BAR));
            sum + bars * radiance(nm, kelvin)
        }) * (BAND.2 * 1.0e-9);
        let rgb = DVec3::new(
            3.240_454_2 * xyz.x - 1.537_138_5 * xyz.y - 0.498_531_4 * xyz.z,
            -0.969_266 * xyz.x + 1.876_010_8 * xyz.y + 0.041_556 * xyz.z,
            0.055_643_4 * xyz.x - 0.204_025_9 * xyz.y + 1.057_225_2 * xyz.z,
        );
        let exitance = STEFAN * kelvin.powi(4) / std::f64::consts::PI;
        Self {
            light: rgb.max(DVec3::ZERO) / xyz.y,
            efficacy: PEAK_EFFICACY * xyz.y / exitance,
        }
    }
}

/// The table, built the first time a star asks for its colour.
static TABLE: LazyLock<Vec<Row>> = LazyLock::new(|| {
    let span = (RANGE.1 / RANGE.0).ln();
    (0..ROWS)
        .map(|row| RANGE.0 * (span * row as f64 / (ROWS - 1) as f64).exp())
        .map(Row::of)
        .collect()
});

/// Returns the row for `kelvin`, read between the two rows around it.
fn lookup(kelvin: f64) -> Row {
    let span = (RANGE.1 / RANGE.0).ln();
    let at = (kelvin.clamp(RANGE.0, RANGE.1) / RANGE.0).ln() / span * (ROWS - 1) as f64;
    let low = (at.floor() as usize).min(ROWS - 2);
    let (a, b, t) = (TABLE[low], TABLE[low + 1], at - low as f64);
    Row {
        light: a.light.lerp(b.light, t),
        efficacy: a.efficacy + (b.efficacy - a.efficacy) * t,
    }
}

/// Returns the linear sRGB colour of the light of a black body at `kelvin`, scaled to a luminance
/// of 1: a colour times a luminance in cd/m2 is that light.
pub fn chroma(kelvin: f64) -> Vec3 {
    lookup(kelvin).light.as_vec3()
}

/// Returns the colour of the light of a black body at `kelvin` in sRGB, its brightest channel 1:
/// the colour the lights of the game read, which turn it back into linear light. The Sun at
/// 5,772 K is a faintly warm white, (1, 0.945, 0.917), a red dwarf of 3,000 K orange, (1, 0.72,
/// 0.43), and a star of 10,000 K blue-white, (0.80, 0.85, 1).
pub fn tint(kelvin: f64) -> Vec3 {
    let light = lookup(kelvin).light;
    let encode = |c: f64| match c <= 0.003_130_8 {
        true => 12.92 * c,
        false => 1.055 * c.powf(1.0 / 2.4) - 0.055,
    };
    let unit = light / light.max_element().max(1.0e-12);
    DVec3::new(encode(unit.x), encode(unit.y), encode(unit.z))
        .clamp(DVec3::ZERO, DVec3::ONE)
        .as_vec3()
}

/// Returns the luminous efficacy of the light of a black body at `kelvin`: the lumens each watt
/// of its light gives the eye. Unit: lm/W.
pub fn efficacy(kelvin: f64) -> f64 {
    lookup(kelvin).efficacy
}
