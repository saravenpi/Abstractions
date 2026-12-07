//! How much light the star gives the camera, in the game scale of light.
//!
//! The game draws its light a tenth of the real one: the Sun at one astronomical unit gives
//! [`Palette::SPACE_LUX`], where it really gives about 125,000 lux, and the exposure was tuned on
//! that scale. Every other star and distance takes the same scale: the illuminance is
//! `L / (4 pi d^2)` times the luminous efficacy of the spectrum of the star (see
//! [`crate::universe::illuminance`]), so a planet twice as far gets a quarter of the light, and a
//! red dwarf, whose light is mostly infrared, lights its warm planet with a fifth of the lux the
//! Sun gives the Earth.

use super::SunDir;
use crate::render::palette::Palette;
use crate::universe::{StarSpec, illuminance, luminance, sun_illuminance};

/// Returns how many lux of the game stand for one real lux.
pub fn scale() -> f64 {
    f64::from(Palette::SPACE_LUX) / sun_illuminance()
}

/// Returns the illuminance `star` gives a surface facing it `distance` metres from its centre in
/// open space. Unit: lux, in the game scale.
pub fn open_lux(star: &StarSpec, distance: f64) -> f32 {
    (illuminance(star, distance) * scale()) as f32
}

/// Returns the mean luminance of the disc of `star`, the same from any distance. Unit: cd/m2, in
/// the game scale.
pub fn disc_luminance(star: &StarSpec) -> f32 {
    (luminance(star.temperature) * scale()) as f32
}

/// Returns the illuminance of `star` at a camera `distance` metres from it in a system that
/// reaches `reach` metres out: [`open_lux`], faded to nothing over the outer half of the reach,
/// so between the stars no star lights the ship as a sun. Unit: lux, in the game scale.
pub fn at_camera(star: &StarSpec, distance: f64, reach: f64) -> f32 {
    let out = ((distance / reach - 0.5) / 0.5).clamp(0.0, 1.0);
    open_lux(star, distance) * (1.0 - out * out * (3.0 - 2.0 * out)) as f32
}

impl SunDir {
    /// Returns the light of the star that reaches the camera as a share of the light of the Sun at
    /// one astronomical unit: what is left past the planet and the eclipses times the open light at
    /// the camera. The glare of the star in the eye grows with it (Stiles and Holladay: the veiling
    /// luminance goes as the illuminance of the source at the eye).
    pub fn share(&self) -> f32 {
        self.lit * self.lux / Palette::SPACE_LUX
    }
}
