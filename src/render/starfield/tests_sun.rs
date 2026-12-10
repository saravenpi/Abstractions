//! Tests of the sun of the system the camera is in: the one star that stays the brightest point of
//! the sky from the edge of its disc out to the edge of its system, and hands over to the field
//! without a jump at either edge.

use bevy::math::DVec3;

use super::specks::{Speck, excess, own_speck, star_speck};
use super::tune::{GAIN_CEIL, SUN_SLOPE, SUN_TOP};
use crate::render::bodies::STAR_POINT;
use crate::render::sky::linear;
use crate::universe::{AU, StarSpec, Universe, system_reach};

/// Returns the sun of the home system of seed 7.
fn sun() -> StarSpec {
    let universe = Universe::new(7);
    universe.system(universe.home().star).star
}

/// Returns the gain a speck of `star` is drawn with: its colour over the linear colour of the star.
fn gain_of(star: &StarSpec, speck: &Speck) -> f32 {
    speck.color.length() / linear(star.color).truncate().length()
}

/// Returns the gain of the speck of `star` seen `distance` metres from its centre, inside its system.
fn gain_at(star: &StarSpec, distance: f64) -> f32 {
    gain_of(star, &own_speck(star, star.pos + DVec3::X * distance))
}

/// From the edge of its disc out to the edge of its system the sun keeps a gain well past the
/// [`GAIN_CEIL`] that every other star stops at, and the gain never rises as the camera goes out.
#[test]
fn the_sun_stays_brighter_than_a_star_out_to_its_system_edge() {
    let star = sun();
    let gains = [
        5.0 * AU,
        20.0 * AU,
        50.0 * AU,
        100.0 * AU,
        system_reach(&star),
    ]
    .map(|distance| gain_at(&star, distance));
    assert!(
        gains.iter().all(|gain| *gain > 1.3 * GAIN_CEIL),
        "{gains:?}"
    );
    assert!(
        gains.windows(2).all(|pair| pair[1] <= pair[0] + 1e-6),
        "{gains:?}"
    );
}

/// The disc of the sun appears where its angle reaches [`STAR_POINT`]. The speck is as bright
/// there as the disc, which is clamped at 9, so it does not jump when the disc comes in.
#[test]
fn the_speck_meets_the_disc_at_the_handover() {
    let star = sun();
    let edge = star.radius / f64::from(STAR_POINT);
    let (inside, outside) = (gain_at(&star, edge * 0.99), gain_at(&star, edge * 1.01));
    assert!(inside > 7.0 && outside > 7.0, "{inside} and {outside}");
    assert!(
        (inside / outside - 1.0).abs() < 0.02,
        "{inside} and {outside}"
    );
}

/// At the edge of its system the sun is drawn as the field draws it beyond the edge, so the next
/// build of the stars changes nothing on screen.
#[test]
fn the_sun_keeps_its_speck_across_the_system_edge() {
    let star = sun();
    let reach = system_reach(&star);
    let inside = gain_at(&star, reach * 0.999);
    let outside = gain_of(
        &star,
        &star_speck(&star, star.pos + DVec3::X * reach * 1.001),
    );
    assert!(
        (inside / outside - 1.0).abs() < 0.01,
        "{inside} and {outside}"
    );
}

/// A star below [`SUN_TOP`] keeps the plain gain, and past it the excess is a power of the light.
#[test]
fn only_the_light_past_the_top_gains_an_excess() {
    assert!((excess(SUN_TOP) - 1.0).abs() < 1e-6);
    assert!((excess(-3.0) - 1.0).abs() < 1e-6);
    assert!((excess(SUN_TOP + 2.0) - 10f32.powf(2.0 * SUN_SLOPE)).abs() < 1e-6);
}

/// The star shader scales the speck by the same excess as the mesh, and its constants are the
/// ones of the mesh.
#[test]
fn the_shader_scales_the_speck_by_the_same_excess() {
    let stars = include_str!("../starfield.wesl");
    assert!(stars.contains(
        "let sized = vec2<f32>(lit.x, lit.y / was.y * excess(flux) / excess(vertex.uv_b.y));"
    ));
    assert!(stars.contains("return pow(10.0, SUN_SLOPE * max(flux - SUN_TOP, 0.0));"));
    assert!(stars.contains(&format!("const SUN_SLOPE: f32 = {SUN_SLOPE:?};")));
    assert!(stars.contains(&format!("const SUN_TOP: f32 = {SUN_TOP:?};")));
}
