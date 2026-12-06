//! The beam of the mining laser, by the diffraction limit. A mirror of diameter `D` focuses light of
//! wavelength `λ` to an Airy disk whose first dark ring has the angular radius `1.22 λ / D`, so the
//! spot at range `L` is `2.44 λ L / D` across (Born and Wolf, Principles of Optics, section 8.5.2;
//! the Rayleigh criterion). A 1 µm beam from a 1 m mirror makes a spot about 24 cm across at
//! 100 km, 12 cm in radius.
//!
//! The rock under the spot spalls only where the beam brings more heat than the rock conducts
//! away: the intensity [`ONSET`] times the area of the spot is lost, the rest spalls rock at
//! [`SPALL`] joules per cubic metre. Close in, the spot is tiny and nearly all the light spalls;
//! the spot grows with the range until the loss takes all of it, at [`reach`].
//!
//! Water and ice take the light within centimetres and need no threshold: all of it heats them.
//! A sea boils off at [`WATER_BOIL`] joules per kilogram, and ice melts, or sublimates in air
//! thinner than the [`TRIPLE`] point, by its latent heat.

use std::f32::consts::PI;

use super::tune::{
    ICE_FUSION, ICE_SUBLIMATION, ICE_WARM, LASER_DRAW, LASER_EFFICIENCY, MIRROR, ONSET, SPALL,
    TRIPLE, WATER_BOIL, WAVELENGTH,
};

/// Returns the power of the light of one mining laser in watts.
pub fn light() -> f32 {
    LASER_DRAW * LASER_EFFICIENCY
}

/// Returns the diameter in metres of the spot of a mirror `mirror` metres across at `range`
/// metres, for light of `wave` metres: `2.44 λ L / D`.
pub fn spot(wave: f32, mirror: f32, range: f32) -> f32 {
    2.44 * wave * range / mirror
}

/// Returns the cubic metres of rock per second `watts` of light spall at `range` metres: the light
/// past what the spot loses at [`ONSET`], over [`SPALL`]; nothing past [`reach`].
pub fn spalled(watts: f32, range: f32) -> f32 {
    let wide = spot(WAVELENGTH, MIRROR, range.max(0.0));
    let lost = ONSET * PI * wide * wide / 4.0;
    (watts - lost).max(0.0) / SPALL
}

/// Returns the range in metres at which the spot of one laser loses all its light: past it the
/// beam warms the rock and spalls none.
pub fn reach() -> f32 {
    let wide = (4.0 * light() / (ONSET * PI)).sqrt();
    wide * MIRROR / (2.44 * WAVELENGTH)
}

/// Returns the kilograms of water per second `watts` of light boil off a sea.
pub fn boiled(watts: f32) -> f32 {
    watts / WATER_BOIL
}

/// Returns the kilograms of ice per second `watts` of light take, under air of `pressure` Earth
/// atmospheres: melted, or sublimated under the triple point of water.
pub fn thawed(watts: f32, pressure: f64) -> f32 {
    let latent = [ICE_FUSION, ICE_SUBLIMATION][usize::from(pressure < TRIPLE)];
    watts / (ICE_WARM + latent)
}
