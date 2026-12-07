//! Tests of the light of the star at the camera: the Sun from one astronomical unit is the light
//! the game was tuned on, the light falls with the square of the distance and grows as the ship
//! closes in, stops growing at the surface, and is nothing between the stars. A red dwarf lights
//! its planet dimmer than the Sun lights the Earth for the same flux.

use super::SunDir;
use super::insolation::{at_camera, disc_luminance, open_lux};
use crate::render::palette::Palette;
use crate::universe::{AU, SUN_MASS, SUN_RADIUS, StarSpec, Universe, efficacy};

/// Returns the home star of seed 57, a G star, made the Sun: one luminosity, one radius, 5,780 K.
fn sun() -> StarSpec {
    let universe = Universe::new(57);
    let star = universe
        .system(universe.planet(universe.home()).id.star)
        .star;
    StarSpec {
        mass: SUN_MASS,
        luminosity: 1.0,
        radius: SUN_RADIUS,
        temperature: 5_780.0,
        ..star
    }
}

/// The Sun from 1 AU gives the light of the game's day, a quarter of it twice as far, a hundred
/// times as much a tenth as far, and no more than at its surface from inside it.
#[test]
fn the_light_falls_with_the_square_of_the_distance() {
    let sun = sun();
    let earth = open_lux(&sun, AU);
    assert!((earth / Palette::SPACE_LUX - 1.0).abs() < 1.0e-4, "{earth}");
    assert!((open_lux(&sun, 2.0 * AU) * 4.0 / earth - 1.0).abs() < 1.0e-4);
    assert!((open_lux(&sun, 0.1 * AU) / (100.0 * earth) - 1.0).abs() < 1.0e-4);
    assert_eq!(open_lux(&sun, 0.5 * SUN_RADIUS), open_lux(&sun, SUN_RADIUS));
}

/// The light at the camera is the open light inside the system, falls without a step over every
/// octave of distance, and is nothing at the edge of the system and beyond.
#[test]
fn the_light_is_nothing_between_the_stars() {
    let (sun, reach) = (sun(), 1.0e14);
    assert_eq!(at_camera(&sun, AU, reach), open_lux(&sun, AU));
    assert_eq!(at_camera(&sun, reach, reach), 0.0);
    assert_eq!(at_camera(&sun, 40.0 * reach, reach), 0.0);
    let lights: Vec<f32> = (0..=2000)
        .map(|i| at_camera(&sun, AU * (reach / AU).powf(f64::from(i) / 2000.0), reach))
        .collect();
    for pair in lights.windows(2) {
        assert!(
            pair[1] <= pair[0] && pair[0] - pair[1] < 0.02 * Palette::SPACE_LUX,
            "{pair:?}"
        );
    }
}

/// A red dwarf at 3,000 K that sends its planet the flux the Earth gets lights it with under a
/// quarter of the lux, and its disc is far dimmer; the disc of the Sun is the same at any distance.
#[test]
fn a_red_dwarf_lights_its_planet_dimly() {
    let sun = sun();
    let dwarf = StarSpec {
        luminosity: 0.01,
        radius: 0.37 * SUN_RADIUS,
        temperature: 3_000.0,
        ..sun.clone()
    };
    let near = open_lux(&dwarf, 0.1 * AU) / open_lux(&sun, AU);
    let wanted = (efficacy(3_000.0) / efficacy(5_780.0)) as f32;
    assert!(
        (near / wanted - 1.0).abs() < 1.0e-3 && near < 0.25,
        "{near}"
    );
    assert!(disc_luminance(&dwarf) < 0.1 * disc_luminance(&sun));
}

/// The glare is fed the light at the camera against the Sun from 1 AU: whole there, a quarter
/// twice as far, nothing in the shadow of the planet.
#[test]
fn the_share_of_the_light_follows_the_lux() {
    let base = SunDir::default();
    assert_eq!(base.share(), 1.0);
    let far = SunDir {
        lux: Palette::SPACE_LUX / 4.0,
        ..base
    };
    assert_eq!(far.share(), 0.25);
    let shade = SunDir { lit: 0.0, ..base };
    assert_eq!(shade.share(), 0.0);
}
