//! Tests of the corona of the star: it takes the light of the disc, its glow starts past the rim and
//! falls as the inverse square of the distance, and it faces the camera.

use super::corona_material::CoronaMaterial;
use super::still;
use crate::render::bodies::tune::CORONA_REACH;
use crate::render::smoothstep;
use crate::universe::Universe;

/// The glow falls as `corona.wesl` writes it, with the same fade out to the reach: it never rises
/// as the distance from the centre grows, it is whole at the rim and it is nothing at the reach.
#[test]
fn the_glow_falls_monotonically_to_nothing_at_its_reach() {
    let fall = |rho: f32| (1.0 - smoothstep(0.6 * CORONA_REACH, CORONA_REACH, rho)) / (rho * rho);
    let values: Vec<f32> = (0..=200)
        .map(|step| fall(1.0 + step as f32 * (CORONA_REACH - 1.0) / 200.0))
        .collect();
    assert!(
        values.windows(2).all(|pair| pair[1] <= pair[0]),
        "{values:?}"
    );
    assert_eq!(fall(1.0), 1.0);
    assert_eq!(fall(CORONA_REACH), 0.0);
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
