//! Eclipse tests: two discs apart cover nothing, a larger disc centred on the star covers all
//! of it, a partial overlap covers a share in between, the bodies at their real places give
//! those shares, and the light of the star, its glare and the light of the sky scale with them.

use std::f64::consts::PI;

use bevy::math::DVec3;

use super::eclipse::{
    CORONA_FROM, CORONA_PEAK, TOTALITY_SKY, corona, covered, overlap, shade, skylight,
};
use super::glare::strength;
use super::moons::eclipse;
use super::sky::SkyUniform;
use crate::universe::{AU, BodyId, PlanetSpec, SUN_RADIUS, Universe};

/// A camera one astronomical unit from a star of the size of the Sun.
const EYE: DVec3 = DVec3::new(AU, 0.0, 0.0);

/// Metres from the camera to the moon of these tests.
const MOON: f64 = 4.0e8;

/// Returns a moon `size` times as wide on the sky as the Sun is from [`EYE`], [`MOON`] metres
/// toward the star and `aside` Sun radii of sky off its centre.
fn moon(size: f64, aside: f64) -> (DVec3, f64) {
    let rim = (SUN_RADIUS / AU).asin();
    let centre = EYE + DVec3::new(-MOON, 0.0, MOON * (aside * rim).tan());
    (centre, size * MOON * rim.sin())
}

/// Discs that do not touch share nothing, a larger disc on the star hides all of it, centred or
/// not, and a smaller one hides the ratio of their areas.
#[test]
fn coverage_is_nothing_apart_and_all_under_a_larger_disc() {
    assert_eq!(overlap(1.0, 1.0, 2.0), 0.0);
    assert_eq!(overlap(1.0, 0.5, 7.0), 0.0);
    assert_eq!(overlap(1.0, 1.2, 0.0), 1.0);
    assert!((overlap(1.0, 1.2, 0.2) - 1.0).abs() < 1.0e-6);
    assert_eq!(overlap(1.0, 1.0, 0.0), 1.0);
    assert!((overlap(1.0, 0.5, 0.0) - 0.25).abs() < 1.0e-12);
    assert!((overlap(1.0, 0.5, 0.5) - 0.25).abs() < 1.0e-12);
    assert_eq!(overlap(0.0, 1.0, 0.0), 0.0);
    assert_eq!(overlap(1.0, 0.0, 0.0), 0.0);
}

/// A partial overlap hides a share strictly between nothing and all, the known share for two
/// equal discs a radius apart, and never less as the discs close in, with no step where the
/// partial case meets the two whole ones.
#[test]
fn a_partial_overlap_is_in_between() {
    let known = 2.0 / 3.0 - 3.0_f64.sqrt() / (2.0 * PI);
    assert!((overlap(1.0, 1.0, 1.0) - known).abs() < 1.0e-12);
    assert!((overlap(0.004, 0.004, 0.004) - known).abs() < 1.0e-9);
    for body in [0.4, 1.0, 1.3] {
        let shares: Vec<f64> = (0..=400)
            .map(|step| overlap(1.0, body, 2.4 * (1.0 - f64::from(step) / 400.0)))
            .collect();
        for pair in shares.windows(2) {
            assert!(pair[1] >= pair[0] - 1.0e-12, "{body}: {pair:?}");
            assert!(pair[1] - pair[0] < 0.02, "{body}: {pair:?}");
        }
        let most = (body * body).min(1.0);
        assert_eq!(shares[0], 0.0);
        assert!((shares[400] - most).abs() < 1.0e-12);
        assert!(
            shares
                .iter()
                .any(|share| *share > 0.01 && *share < most - 0.01)
        );
    }
}

/// From the real places: a moon wider than the star on its centre hides it all, one off to the
/// side hides nothing, one half way hides a part, a narrower one leaves a ring, and a body
/// behind the star hides nothing however large.
#[test]
fn bodies_cover_the_star_from_their_real_places() {
    assert_eq!(covered(EYE, SUN_RADIUS, moon(1.2, 0.0)), 1.0);
    assert_eq!(covered(EYE, SUN_RADIUS, moon(1.2, 2.3)), 0.0);
    let part = covered(EYE, SUN_RADIUS, moon(1.2, 1.0));
    assert!(part > 0.3 && part < 0.7, "{part}");
    let ring = covered(EYE, SUN_RADIUS, moon(0.5, 0.0));
    assert!((ring - 0.25).abs() < 1.0e-3, "{ring}");
    let behind = (DVec3::new(-AU, 0.0, 0.0), 50.0 * SUN_RADIUS);
    assert_eq!(covered(EYE, SUN_RADIUS, behind), 0.0);
    let inside = (EYE + DVec3::new(-10.0, 0.0, 5.0), 1.0e6);
    assert_eq!(covered(EYE, SUN_RADIUS, inside), 1.0);
}

/// Returns the home planet of seed 7 without rings, a moon half its radius ten radii out
/// on the side of the star at time 0, and the radius of their star.
fn family() -> ([PlanetSpec; 2], f64) {
    let universe = Universe::new(7);
    let mut planet = universe.planet(universe.home());
    planet.rings = None;
    let sun = (-planet.position(0.0)).normalize();
    let moon = PlanetSpec {
        id: BodyId {
            moon: 1,
            ..planet.id
        },
        radius: planet.radius * 0.5,
        orbit_radius: planet.radius * 10.0,
        orbit_phase: (-sun.z).atan2(sun.x),
        host: Some(planet.orbit()),
        ..planet.clone()
    };
    let star = universe.system(planet.id.star).star.radius;
    ([planet, moon], star)
}

/// The light that reaches a point is what the moon leaves of the disc of the star: none under
/// the moon, all of it to the side, a share in between across the edge of its shadow, and the
/// glare of the star in space follows it one for one.
#[test]
fn the_light_scales_with_the_covered_share() {
    let ([planet, moon], star) = family();
    let centre = planet.position(0.0);
    let noon = centre + (-centre).normalize() * planet.radius;
    let lights: Vec<f32> = (0..=300)
        .map(|step| {
            let at = noon + DVec3::Y * (planet.radius * 1.5 * f64::from(step) / 300.0);
            let open = eclipse(at, star, [&planet, &moon].into_iter(), planet.id, 0.0);
            let hidden = covered(at, star, (moon.position(0.0), moon.radius));
            assert_eq!(open, 1.0 - hidden);
            assert_eq!(strength(open, 0.0, 1.0), open);
            open
        })
        .collect();
    assert_eq!((lights[0], lights[300]), (0.0, 1.0));
    assert!(lights.windows(2).all(|pair| pair[1] >= pair[0]));
    assert!(lights.iter().any(|light| *light > 0.2 && *light < 0.8));
    let alone = eclipse(noon, star, [&planet].into_iter(), planet.id, 0.0);
    assert_eq!(alone, 1.0);
}

/// By day under the air the sky keeps the share of the star left, down to the dark of
/// totality; at night and under no air an eclipse takes nothing from it.
#[test]
fn the_sky_dims_with_the_star_by_day() {
    assert_eq!(skylight(0.0, 1.0), 1.0);
    assert_eq!(skylight(1.0, 0.0), 1.0);
    assert!((skylight(1.0, 1.0) - TOTALITY_SKY).abs() < 1.0e-6);
    assert!((skylight(0.5, 1.0) - 0.5 * (1.0 + TOTALITY_SKY)).abs() < 1.0e-6);
    let dims: Vec<f32> = (0..=50).map(|i| skylight(i as f32 / 50.0, 0.8)).collect();
    assert!(dims.windows(2).all(|pair| pair[1] < pair[0]));
}

/// The corona shows only once the disc is all but covered, and the dome takes the eclipse: the
/// glow of the star in the air keeps the share left and the corona starts at the rim of the star.
#[test]
fn the_corona_shows_at_totality() {
    assert_eq!(corona(0.0), 0.0);
    assert_eq!((corona(CORONA_FROM), corona(1.0)), (0.0, 1.0));
    assert!(corona(0.99) > 0.0 && corona(0.99) < 1.0);
    let mut sky = SkyUniform::default();
    sky.sun.w = 0.8;
    shade(&mut sky, 0.25, (0.005, 2.0));
    assert!((sky.sun.w - 0.6).abs() < 1.0e-6);
    assert_eq!((sky.galaxy.w, sky.to_galaxy_x.w), (0.0, 0.005));
    shade(&mut sky, 1.0, (0.005, 2.0));
    assert_eq!((sky.sun.w, sky.galaxy.w), (0.0, 2.0));
    let shader = include_str!("sky.wesl");
    for line in [
        format!("const CORONA_PEAK: f32 = {CORONA_PEAK:?};"),
        "let off = max(length(v - sky.sun.xyz) / max(sky.to_galaxy_x.w, 0.000001), 1.0);".into(),
        "return CORONA_PEAK * max(sky.galaxy.w, 0.0) / (off * off * off);".into(),
        "let glare = halo(v) + corona(v);".into(),
    ] {
        assert!(shader.contains(line.as_str()), "sky.wesl lacks `{line}`");
    }
}
