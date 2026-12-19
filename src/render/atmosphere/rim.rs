//! The rim of air around a body seen from space: the halo shell is as thick as the air of the
//! body, and never thinner than a pixel and a half, so it stays a steady line from afar.

use bevy::camera::Exposure;

use crate::render::palette::Palette;
use crate::render::sun::open_lux;
use crate::universe::{PlanetSpec, StarSpec};

/// Radius of the thickest halo shell in planet radii: the halo of a body whose air is deep against
/// its size, or of a small one far away.
pub const HALO_SCALE: f32 = 1.045;

/// Least thickness of the halo as an angle in radians: about a pixel and a half at native 720p and
/// the default 75-degree vertical field of view.
pub const RIM: f32 = 0.0028;

/// Returns the radius of the halo shell of `planet` in its radii, when its radius covers `angle`
/// radians: the top of its air, at least [`RIM`] above its ground, at most [`HALO_SCALE`].
pub fn halo_scale(planet: &PlanetSpec, angle: f32) -> f32 {
    let air = (planet.atmosphere_height / planet.radius.max(1.0)) as f32;
    let least = RIM / angle.max(f32::MIN_POSITIVE);
    1.0 + air.max(least).min(HALO_SCALE - 1.0)
}

/// Brightness of the rim of the home air at the limb at reference exposure. Denser air brightens it
/// by at most `sqrt(2.5)`, keeping the rim a soft atmospheric veil well below bloom.
pub const RIM_PEAK: f32 = 0.24;

/// Returns the peak rim luminance in cd/m2 for a planet at `distance` metres from `star`, scaled
/// by its combined air and altitude `weight`.
pub fn rim_luminance(weight: f32, star: Option<&StarSpec>, distance: f64) -> f32 {
    let lux = star.map_or(Palette::SPACE_LUX, |s| open_lux(s, distance));
    let ref_white = 1.2 * Exposure::EV100_BLENDER.exp2();
    weight * RIM_PEAK * (lux / Palette::SPACE_LUX) * ref_white
}

/// Returns the scale height of the air of `planet` in its radii: the air thins by a factor e over
/// this share of the radius, and the rim falls off over it.
pub fn scale_share(planet: &PlanetSpec) -> f32 {
    (planet.scale_height() / planet.radius.max(1.0)) as f32
}
