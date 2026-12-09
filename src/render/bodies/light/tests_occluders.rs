//! Tests that a body takes the shadows of the bodies between it and its star point by point: the
//! shadow lies under the body that casts it, and the nearest bodies are the ones kept.

use bevy::math::{DQuat, DVec3};
use bevy::prelude::*;

use super::super::tune::OCCLUDERS;
use super::occluders::of;
use crate::render::eclipse::overlap;

/// Returns the share of a star of the angular radius `star` that the shadow `occluder` hides at a
/// point `q` of a body, in radii of the body, when the star shines from the unit direction `sun`:
/// the twin of the share `bodies.wesl` works out for each pixel.
fn share(q: DVec3, sun: DVec3, star: f64, occluder: Vec4) -> f64 {
    let w = occluder.truncate().as_dvec3() - q;
    let along = w.dot(sun);
    if occluder.w <= 0.0 || along <= 0.0 {
        return 0.0;
    }
    let apart = (w - sun * along).length().atan2(along);
    let body = (f64::from(occluder.w) / w.length()).min(1.0).asin();
    overlap(star, body, apart)
}

/// Returns whether two vectors agree to a ten thousandth of a radius, as the tests of this file read them.
fn close(a: Vec4, b: Vec4) -> bool {
    (a - b).abs().max_element() < 1.0e-4
}

/// A body half a radius across, two radii sunward of the planet, hides the star from the point of
/// the planet under it all of it, and from a point a quarter turn round nothing: the shadow lies
/// where it falls, and the globe is not darkened as a whole.
#[test]
fn the_shadow_lies_under_the_body_only() {
    let occluder = Vec4::new(2.0, 0.0, 0.0, 0.5);
    let (sun, star) = (DVec3::X, 0.01);
    assert!(share(DVec3::X, sun, star, occluder) > 0.99);
    assert_eq!(share(DVec3::Z, sun, star, occluder), 0.0);
}

/// The bodies kept are the ones between the star and the planet that reach it, nearest first: a
/// body behind the planet and one off to the side past reach are left out.
#[test]
fn the_nearest_bodies_between_the_star_and_the_planet_cast_shadows() {
    let pos = DVec3::new(1.0e11, 0.0, 0.0);
    let radius = 6.0e6;
    let near = (pos - DVec3::X * 3.0e8, 1.0e6);
    let far = (pos - DVec3::X * 9.0e8, 1.0e6);
    let behind = (pos + DVec3::X * 1.0e8, 1.0e6);
    let aside = (pos - DVec3::X * 3.0e8 + DVec3::Y * 1.0e8, 1.0e6);
    let out = of(
        (pos, radius),
        [far, behind, near, aside].into_iter(),
        DQuat::IDENTITY,
    );
    assert!(close(out[0], Vec4::new(-50.0, 0.0, 0.0, 1.0e6 / 6.0e6)));
    assert!(close(out[1], Vec4::new(-150.0, 0.0, 0.0, 1.0e6 / 6.0e6)));
    assert!(out[2..].iter().all(|slot| *slot == Vec4::ZERO));
}

/// Past [`OCCLUDERS`] bodies in the way, the planet takes the nearest that many and no more.
#[test]
fn only_the_nearest_few_are_kept() {
    let pos = DVec3::new(1.0e11, 0.0, 0.0);
    let others = (1..=OCCLUDERS + 2)
        .rev()
        .map(|step| (pos - DVec3::X * (step as f64 * 1.0e8), 1.0e6));
    let out = of((pos, 6.0e6), others, DQuat::IDENTITY);
    assert!(out.iter().all(|slot| slot.w > 0.0));
    assert!(close(
        out[0],
        Vec4::new(-1.0e8 / 6.0e6, 0.0, 0.0, 1.0e6 / 6.0e6)
    ));
    assert!(out.windows(2).all(|pair| pair[0].x > pair[1].x));
}
