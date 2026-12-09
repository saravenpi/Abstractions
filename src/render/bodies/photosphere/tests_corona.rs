//! Tests of the corona of the star: it takes the light of the disc, its glow starts past the rim and
//! falls as the inverse square of the distance, its reach follows the luminance of the disc, it
//! fades in where the disc appears and out as the glow would fill the view, and it faces the camera.

use super::corona_material::CoronaMaterial;
use super::corona_shape::{reach, strength};
use super::still;
use crate::render::bodies::STAR_POINT;
use crate::render::bodies::tune::{CORONA_LEAST, CORONA_MOST};
use crate::render::smoothstep;
use crate::universe::Universe;

/// Reach in radii that the fall test samples, a typical reach of a bright star.
const SAMPLE: f32 = 20.0;

/// The glow falls as `corona.wesl` writes it, with the same fade out to the reach: it never rises
/// as the distance from the centre grows, it is whole at the rim and it is nothing at the reach.
#[test]
fn the_glow_falls_monotonically_to_nothing_at_its_reach() {
    let fall = |rho: f32| (1.0 - smoothstep(0.6 * SAMPLE, SAMPLE, rho)) / (rho * rho);
    let values: Vec<f32> = (0..=200)
        .map(|step| fall(1.0 + step as f32 * (SAMPLE - 1.0) / 200.0))
        .collect();
    assert!(
        values.windows(2).all(|pair| pair[1] <= pair[0]),
        "{values:?}"
    );
    assert_eq!(fall(1.0), 1.0);
    assert_eq!(fall(SAMPLE), 0.0);
}

/// The corona takes the colour and the luminance of the disc of its star, so each star glows in its
/// own light, and its glow reaches past the rim of the disc.
#[test]
fn the_corona_takes_the_light_of_the_disc() {
    let universe = Universe::new(11);
    let star = universe.system(universe.home().star).star;
    let corona = CoronaMaterial::of(&star).corona;
    assert_eq!(corona.disc, still(&star).color);
    assert!(corona.disc.w > 0.0, "{corona:?}");
    assert!(corona.shape.x > 1.0 && corona.shape.y > 0.0, "{corona:?}");
}

/// The glow starts at the rim, outside the disc, and falls as the inverse square of the distance
/// from the centre: the shader keeps the disc out and divides by the square of the radius.
#[test]
fn the_glow_starts_at_the_rim_and_falls_as_the_inverse_square() {
    let shader = include_str!("corona.wesl");
    assert!(shader.contains("if (rho < 1.0) {"));
    assert!(
        shader.contains(
            "(1.0 - smoothstep(FADE * corona.shape.x, corona.shape.x, rho)) / (rho * rho)"
        )
    );
}

/// The glow is a billboard: the shader lays its corners on the right and up axes of the camera, so
/// the glow faces the viewer from any direction.
#[test]
fn the_glow_faces_the_camera() {
    let shader = include_str!("corona.wesl");
    assert!(shader.contains(
        "view.world_from_view[0].xyz * corner.x + view.world_from_view[1].xyz * corner.y"
    ));
}

/// The glow is scaled by the strength of the corona in `shape.z`, which `place` sets from the size
/// of the disc: the shader reads it in the light it adds.
#[test]
fn the_glow_is_scaled_by_the_strength_of_the_corona() {
    let shader = include_str!("corona.wesl");
    assert!(shader.contains("corona.shape.y * corona.shape.z * corona.disc.w * fall"));
}

/// The reach follows the luminance of the disc: the Sun, at about 1.8e8 cd/m2 in the game scale,
/// reaches about 21 radii, a dimmer disc less and a brighter one more, and never past the least or
/// the most.
#[test]
fn the_reach_follows_the_luminance_of_the_disc() {
    assert!((reach(1.8e8) - 21.4).abs() < 0.2, "{}", reach(1.8e8));
    assert!(reach(1.0e6) <= reach(1.0e8) && reach(1.0e8) <= reach(1.8e8));
    assert!(reach(1.8e8) <= reach(1.0e10));
    assert_eq!(reach(0.0), CORONA_LEAST);
    assert_eq!(reach(1.0e12), CORONA_MOST);
}

/// The corona rises from nothing where the disc appears to whole at twice that angle, and it is
/// gone when its glow would fill the view: the close approach is not a white veil.
#[test]
fn the_corona_fades_in_with_the_disc_and_out_as_it_fills_the_view() {
    assert_eq!(strength(STAR_POINT, SAMPLE), 0.0);
    assert!((strength(2.0 * STAR_POINT, SAMPLE) - 1.0).abs() < 1.0e-6);
    assert_eq!(strength(0.05, SAMPLE), 0.0);
}
