//! Tests of the diagram of a system: where each body is drawn and how wide its disc is.

use bevy::math::DVec3;
use bevy::prelude::*;

use super::{
    GIANT, LARGE, MOON, MOON_DROP, MOON_PITCH, PLANET, RIM, SMALL, STAR, disc, layout, ring, solid,
};
use crate::computer::{Line, Target};
use crate::space::UniPos;
use crate::universe::{BodyId, PlanetClass, StarId, Universe};

/// Returns a row for `target`, whose centre is `at` metres from the star.
pub fn row(target: Target, at: DVec3) -> Line {
    Line {
        title: String::new(),
        detail: String::new(),
        target,
        distance: at.length(),
        visited: true,
        at: UniPos::default() + at,
    }
}

/// Returns the body `index` of the default star, or its moon `moon`.
pub fn body(index: u8, moon: u8) -> Target {
    Target::Body(BodyId {
        index,
        moon,
        ..default()
    })
}

/// A star, a planet to the east with two moons, and a planet four times farther to the north
/// with one moon, as the system tab lists them.
pub fn system() -> Vec<Line> {
    let (east, north) = (DVec3::X, DVec3::NEG_Z);
    vec![
        row(Target::Star(StarId::default()), DVec3::ZERO),
        row(body(0, 0), east * 1.0e10),
        row(body(0, 1), east * 1.0e10 + north * 4.0e8),
        row(body(0, 2), east * 1.0e10 - east * 9.0e8),
        row(body(1, 0), north * 4.0e10),
        row(body(1, 1), north * 4.0e10 + east * 3.0e8),
    ]
}

/// The star is in the middle, and each planet is on its ring at its true bearing. The rings
/// are evenly apart whatever the true distances, and the outermost one is the rim.
#[test]
fn planets_sit_on_even_rings_at_their_bearing() {
    let spots = layout(&system());
    assert_eq!(spots[0], Vec2::ZERO);
    assert!(spots[1].distance(Vec2::X * ring(0, 2)) < 1e-5);
    assert!(spots[4].distance(Vec2::Y * RIM) < 1e-5);
    assert!((ring(1, 2) - RIM).abs() < 1e-6);
    let steps: Vec<f32> = (0..8).map(|rank| ring(rank, 8)).collect();
    let even = steps
        .windows(2)
        .all(|pair| (pair[1] - pair[0] - steps[1] + steps[0]).abs() < 1e-5);
    assert!(even && steps[0] > 0.14);
}

/// The moons stand in a row under their planet, centred on it, and never on its disc.
#[test]
fn moons_stand_in_a_row_under_their_planet() {
    let spots = layout(&system());
    let (planet, first, second) = (spots[1], spots[2], spots[3]);
    assert!((first.y - (planet.y - MOON_DROP)).abs() < 1e-6);
    assert!((second.x - first.x - MOON_PITCH).abs() < 1e-6);
    assert!((0.5 * (first.x + second.x) - planet.x).abs() < 1e-6);
    assert!((spots[5].x - spots[4].x).abs() < 1e-6);
}

/// A chart with no row draws nothing, and a planet on the star itself still gets a place.
#[test]
fn odd_charts_still_lay_out() {
    assert!(layout(&[]).is_empty());
    let lines = [
        row(Target::Star(StarId::default()), DVec3::ZERO),
        row(body(0, 0), DVec3::ZERO),
    ];
    assert_eq!(layout(&lines)[1], Vec2::X * RIM);
}

/// A disc is sized by what the body is: a star, a gas giant, a planet with ground in three
/// steps by its radius, or a moon. A planet whose record is not known takes the middle step.
#[test]
fn discs_are_sized_by_class() {
    let universe = Universe::new(2);
    let mut world = universe.planet(universe.home());
    let star = Target::Star(StarId::default());
    assert_eq!(disc(star, None, true), STAR);
    world.radius = 6.0e6;
    assert_eq!(disc(body(0, 0), Some(&world), true), PLANET);
    assert_eq!(solid(Some(2.0e6)), SMALL);
    assert_eq!(solid(Some(2.0e7)), LARGE);
    const { assert!(SMALL < PLANET && PLANET < LARGE && LARGE < GIANT) };
    world.record.class = PlanetClass::GasGiant;
    assert_eq!(disc(body(0, 0), Some(&world), true), GIANT);
    assert_eq!(disc(body(0, 0), None, true), PLANET);
    assert_eq!(disc(body(0, 1), None, true), MOON);
    assert!(disc(star, None, false) < STAR);
}
