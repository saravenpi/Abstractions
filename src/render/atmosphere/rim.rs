//! The rim of air around a body seen from space: the halo shell is as thick as the air of the
//! body, and never thinner than a pixel and a half, so it stays a steady line from afar.

use crate::universe::PlanetSpec;

/// Radius of the thickest halo shell in planet radii: the halo of a body whose air is deep against
/// its size, or of a small one far away.
pub const HALO_SCALE: f32 = 1.08;

/// Least thickness of the halo as an angle in radians: a game pixel and a half at the default field
/// of view, 75 degrees over 360 rows.
pub const RIM: f32 = 0.0064;

/// Returns the radius of the halo shell of `planet` in its radii, when its radius covers `angle`
/// radians: the top of its air, at least [`RIM`] above its ground, at most [`HALO_SCALE`].
pub fn halo_scale(planet: &PlanetSpec, angle: f32) -> f32 {
    let air = (planet.atmosphere_height / planet.radius.max(1.0)) as f32;
    let least = RIM / angle.max(f32::MIN_POSITIVE);
    1.0 + air.max(least).min(HALO_SCALE - 1.0)
}

/// Brightness of the rim of the home air at the limb, in scene light. Denser air brightens it by at
/// most a factor of `sqrt(2.5)`, so the brightest rim stays under 0.99, where the bloom of the
/// camera starts: a rim never blooms into a halo.
pub const RIM_PEAK: f32 = 0.6;

/// Returns the scale height of the air of `planet` in its radii: the air thins by a factor e over
/// this share of the radius, and the rim falls off over it.
pub fn scale_share(planet: &PlanetSpec) -> f32 {
    (planet.scale_height() / planet.radius.max(1.0)) as f32
}
