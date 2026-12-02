//! Tests of the dot of a far body: a lit body keeps its pixel, and a body that stands between
//! the camera and the star, its night side to the camera, is not grown into a black disc over
//! the star.

use bevy::math::DVec3;

use super::dot::{PLANET_ANGLE, least};
use crate::universe::{AU, SUN_RADIUS};

/// A camera one astronomical unit from the star.
const EYE: DVec3 = DVec3::new(AU, 0.0, 0.0);

/// A body past the star, or out past the camera, shows its lit side and keeps the whole dot,
/// grown with what it draws.
#[test]
fn a_lit_body_keeps_its_dot() {
    let behind = DVec3::new(-0.05 * AU, 0.0, 0.01 * AU);
    let outer = DVec3::new(5.0 * AU, 0.0, 0.3 * AU);
    assert_eq!(least(1.0, behind, EYE), PLANET_ANGLE);
    assert_eq!(least(1.0, outer, EYE), PLANET_ANGLE);
    assert_eq!(least(2.0, outer, EYE), 2.0 * PLANET_ANGLE);
}

/// A hot planet that crosses the disc of the star gets no dot: its dot was three quarters of
/// the radius of the Sun seen from one unit, an opaque black disc on the centre of the star.
#[test]
fn a_body_in_front_of_the_star_is_not_grown() {
    assert!(PLANET_ANGLE > 0.7 * (SUN_RADIUS / AU) as f32);
    for side in [-0.004, 0.0, 0.004] {
        let crossing = DVec3::new(0.05 * AU, 0.0, side * AU);
        assert_eq!(least(1.0, crossing, EYE), 0.0, "{side}");
    }
}

/// The dot only grows as the body shows more of its lit side, round its whole orbit.
#[test]
fn the_dot_grows_with_the_lit_share() {
    let dots: Vec<f32> = (0..=180)
        .map(|step| {
            let turn = f64::from(step).to_radians();
            let pos = DVec3::new(turn.cos(), 0.0, turn.sin()) * (0.3 * AU);
            least(1.0, pos, EYE)
        })
        .collect();
    assert_eq!((dots[0], dots[180]), (0.0, PLANET_ANGLE));
    assert!(dots.windows(2).all(|pair| pair[1] >= pair[0]), "{dots:?}");
}
