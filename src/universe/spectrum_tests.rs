//! Tests of the light of a star from its temperature: the colour of known stars, the illuminance
//! of the Sun at the Earth, the darkening of the rim of the disc, and the convection of a red
//! dwarf against a Sun.

use super::*;

/// Returns the luminance of a linear sRGB colour.
fn luma(light: bevy::math::Vec3) -> f32 {
    0.2126 * light.x + 0.7152 * light.y + 0.0722 * light.z
}

/// The Sun at 5,772 K is close to white and faintly warm, a red dwarf at 3,000 K orange and a
/// star at 10,000 K blue-white. Every colour is in sRGB with its brightest channel at 1.
#[test]
fn known_stars_have_their_colours() {
    let sun = tint(5_772.0);
    assert!(sun.min_element() > 0.9, "{sun}");
    assert!(sun.x >= sun.y && sun.y >= sun.z, "{sun}");
    let dwarf = tint(3_000.0);
    assert_eq!(dwarf.x, 1.0);
    assert!(dwarf.y > 0.62 && dwarf.y < 0.8, "{dwarf}");
    assert!(dwarf.z > 0.3 && dwarf.z < 0.55, "{dwarf}");
    let hot = tint(10_000.0);
    assert_eq!(hot.z, 1.0);
    assert!(hot.x > 0.7 && hot.x < hot.y && hot.y < 1.0, "{hot}");
    for kelvin in [2_500.0, 4_000.0, 7_000.0, 30_000.0, 47_000.0] {
        let colour = tint(kelvin);
        assert!(
            colour.min_element() > 0.0 && colour.max_element() == 1.0,
            "{kelvin}: {colour}"
        );
        assert!((luma(chroma(kelvin)) - 1.0).abs() < 0.02, "{kelvin}");
    }
}

/// The Sun lights a surface facing it at 1 AU with about 128,000 lux above the air: the black
/// body of its temperature gives within 5 percent of it, at about 92 lm/W. A red dwarf gives a
/// quarter of the lumens per watt, and the disc of the Sun is near 1.8e9 cd/m2.
#[test]
fn the_sun_gives_its_daylight_at_one_au() {
    let lux = sun_illuminance();
    assert!((lux / 128_000.0 - 1.0).abs() < 0.05, "{lux}");
    let sun = efficacy(5_772.0);
    assert!(sun > 88.0 && sun < 96.0, "{sun}");
    let dwarf = efficacy(3_000.0);
    assert!(dwarf > 15.0 && dwarf < 26.0, "{dwarf}");
    let disc = luminance(5_772.0);
    assert!(disc > 1.6e9 && disc < 2.0e9, "{disc}");
}

/// The illuminance of a star falls with the square of the distance and stops growing at its
/// surface, and the home star lights its planet near the flux the planet gets.
#[test]
fn illuminance_falls_with_the_square_of_the_distance() {
    let universe = Universe::new(57);
    let home = universe.planet(universe.home());
    let star = universe.system(home.id.star).star;
    let near = illuminance(&star, AU);
    assert!((illuminance(&star, 2.0 * AU) * 4.0 / near - 1.0).abs() < 1.0e-9);
    assert_eq!(illuminance(&star, 0.0), illuminance(&star, star.radius));
    let flux = star.luminosity * STARLIGHT / (home.orbit_radius / AU).powi(2);
    let lit = illuminance(&star, home.orbit_radius);
    assert!((lit / (flux * efficacy(star.temperature)) - 1.0).abs() < 1.0e-9);
}

/// The disc is whole at its centre and falls to `1 - a - b` at its rim, about a quarter for the
/// Sun, never brighter toward the rim, and its mean is the centre over [`centre`].
#[test]
fn the_rim_of_the_disc_is_darker() {
    for kelvin in [3_000.0, 4_500.0, 5_772.0, 9_000.0, 30_000.0] {
        let law = limb(kelvin);
        assert_eq!(darkening(1.0, law), 1.0);
        let rim = darkening(0.0, law);
        assert!(rim > 0.1 && rim < 0.75, "{kelvin}: {rim}");
        let steps: Vec<f64> = (0..=100)
            .map(|i| darkening(f64::from(i) / 100.0, law))
            .collect();
        assert!(steps.windows(2).all(|pair| pair[1] >= pair[0]), "{kelvin}");
        let mean: f64 = (0..1000)
            .map(|i| (f64::from(i) + 0.5) / 1000.0)
            .map(|mu| darkening(mu, law) * 2.0 * mu / 1000.0)
            .sum();
        assert!((mean * centre(law) - 1.0).abs() < 1.0e-4, "{kelvin}");
    }
    let sun = darkening(0.0, limb(5_772.0));
    assert!(sun > 0.2 && sun < 0.32, "{sun}");
}

/// Returns the home star of seed 57, a G star.
fn g_star() -> StarSpec {
    let universe = Universe::new(57);
    universe
        .system(universe.planet(universe.home()).id.star)
        .star
}

/// A red dwarf has smaller, fainter granules than a Sun, and a star over the Kraft break no spots
/// and no granulation past 8,000 K.
#[test]
fn convection_follows_the_temperature() {
    let sun = g_star();
    let dwarf = StarSpec {
        mass: 0.2 * SUN_MASS,
        radius: 0.25 * SUN_RADIUS,
        temperature: 3_200.0,
        ..sun.clone()
    };
    let (own, small) = (Convection::of(&sun), Convection::of(&dwarf));
    assert!(own.granule > 5.0e5 && own.granule < 2.0e6, "{own:?}");
    assert!(
        small.granule < own.granule && small.contrast < own.contrast,
        "{small:?}"
    );
    let hot = Convection::of(&StarSpec {
        temperature: 9_000.0,
        ..sun
    });
    assert_eq!((hot.spots, hot.contrast), (0.0, 0.0));
}

/// An old star turns slower and has fewer spots than a young one.
#[test]
fn a_young_star_turns_fast_and_is_spotted() {
    let sun = g_star();
    let young = Convection::of(&StarSpec {
        age: 1.0e8 * YEAR,
        ..sun.clone()
    });
    let old = Convection::of(&StarSpec {
        age: 1.0e10 * YEAR,
        ..sun
    });
    assert!(
        young.turn < old.turn && young.spots > old.spots,
        "{young:?} {old:?}"
    );
}
