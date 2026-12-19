//! Rim tests: the halo of a body is as thick as its air from near, never thinner than a pixel and
//! a half from afar, never fatter than it ever was, falls off over its scale height and stays
//! under the bloom of the camera.

use super::rim::{HALO_SCALE, RIM, RIM_PEAK, halo_scale, scale_share};
use crate::universe::{PlanetSpec, Universe};

/// Returns the home planet of seed 7.
fn home() -> PlanetSpec {
    let universe = Universe::new(7);
    universe.planet(universe.home())
}

/// From the hand-over the halo of the home planet is the top of its air, a few hundredths of its
/// radius and less than the old fixed shell of 1.08 radii.
#[test]
fn near_the_halo_is_as_thick_as_the_air() {
    let planet = home();
    let air = (planet.atmosphere_height / planet.radius) as f32;
    assert!(air > 0.0 && air < HALO_SCALE - 1.0, "{air}");
    let scale = halo_scale(&planet, 1.0 / 1.5);
    assert!(
        (scale - (1.0 + air.max(RIM * 1.5))).abs() < 1.0e-6,
        "{scale}"
    );
}

/// From afar the halo stays at least [`RIM`] radians wide, and it never grows past the old
/// shell, however small the body is on the screen.
#[test]
fn far_the_halo_keeps_a_steady_width() {
    let planet = home();
    for angle in [0.1, 0.02, 0.01] {
        let wide = (halo_scale(&planet, angle) - 1.0) * angle;
        assert!(wide >= RIM - 1.0e-6 || halo_scale(&planet, angle) >= HALO_SCALE - 1.0e-6);
    }
    assert!((halo_scale(&planet, 1.0e-6) - HALO_SCALE).abs() < 1.0e-6);
}

/// The brightest rim, the home air at the limb, stays under the level where the bloom of the camera
/// starts: its threshold of 1.8 less a softness of 0.45 of it. The densest air is 1.5 deeper than
/// the home air, so its haze is `sqrt(2.5)` at most.
#[test]
fn the_rim_stays_under_the_bloom_knee() {
    const BLOOM_KNEE: f32 = 1.8 * (1.0 - 0.45);
    assert!(RIM_PEAK * (1.0 + 1.5_f32).sqrt() < BLOOM_KNEE);
}

/// The scale height is a twelfth of the air from the ground to its top, and the rim falls off over it.
#[test]
fn the_rim_falls_off_over_the_scale_height() {
    let planet = home();
    let share = f64::from(scale_share(&planet));
    assert!((share * 12.0 - planet.atmosphere_height / planet.radius).abs() < 1.0e-6);
}

/// The halo shader traces the analytical sphere from `halo.orb` and fades smoothly across the limb
/// instead of cutting off polygon facets with `step`.
#[test]
fn the_halo_shader_uses_the_analytical_sphere() {
    let wesl = include_str!("../atmosphere.wesl");
    assert!(wesl.contains("halo.orb"));
    assert!(!wesl.contains("step(facing, limb)"));
}

/// The rim falls off as `exp(-alt / scale height)` from the limb, and its sun term reads the sun at
/// the tangent point: dark past `SUN_EDGE` on the night side and no facing of the shell.
#[test]
fn the_halo_shader_falls_off_with_the_scale_height() {
    let wesl = include_str!("../atmosphere.wesl");
    assert!(wesl.contains("exp(-alt / max(halo.height.x"));
    assert!(wesl.contains("dot(normalize(perp), halo.light.xyz)"));
    assert!(wesl.contains("const SUN_EDGE: vec2<f32> = vec2<f32>(-0.12, 0.65);"));
    assert!(!wesl.contains("facing"));
}

/// The twilight of the rim takes the Rayleigh ratio of the sky in `daylight.wesl`, so the rim
/// reddens toward the terminator the way the sky does.
#[test]
fn the_rim_reddens_with_the_sky_scattering() {
    let sky = include_str!("../daylight.wesl");
    let wesl = include_str!("../atmosphere.wesl");
    assert!(sky.contains("const DEPTH: vec3<f32> = vec3<f32>(0.045, 0.10, 0.23);"));
    assert!(wesl.contains("const RAYLEIGH: vec3<f32> = vec3<f32>(0.045, 0.10, 0.23);"));
}
