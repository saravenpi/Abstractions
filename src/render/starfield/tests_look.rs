//! Tests of how the stars look: the air makes them flicker on the ground and not in space, the
//! flicker follows the air mass the star is seen through, and a star draws a clean halo.

use super::shine;
use super::tune::CORE_RADIUS;
use super::{TWINKLE_DEPTH, scintillation};

/// Space has no air over the camera, so the stars do not flicker there.
#[test]
fn space_does_not_twinkle_the_stars() {
    assert_eq!(scintillation(0.0), 0.0);
}

/// On the ground the air takes all of the depth at the zenith, thinner air takes less, and no
/// air takes more than the whole.
#[test]
fn the_air_of_the_ground_twinkles_the_stars_most() {
    assert_eq!(scintillation(1.0), TWINKLE_DEPTH);
    let thin = scintillation(0.3);
    assert!(thin > 0.0 && thin < TWINKLE_DEPTH, "{thin}");
    assert_eq!(scintillation(2.0), TWINKLE_DEPTH);
}

/// The shader scales the flicker by the air mass, 1 over the sine of the altitude of the star,
/// so a star near the horizon twinkles more than one overhead, and it flickers on the clock.
#[test]
fn the_shader_twinkles_by_air_mass() {
    let shader = include_str!("../starfield.wesl");
    assert!(shader.contains("let mass = 1.0 / max(dot(dir, stars.dome.xyz), TWINKLE_LOW);"));
    assert!(shader.contains("let flick = twinkle(seen.dir, hash31(floor(built * 4096.0)));"));
    assert!(shader.contains("sized.y * sky * share * flick"));
}

/// A star draws a clean halo: its core, the scatter around it and the wing of its light. It throws
/// no diffraction spikes, which at this size would read as a small cross.
#[test]
fn a_star_draws_a_clean_halo_without_spikes() {
    let shader = include_str!("../starfield.wesl");
    assert!(!shader.contains("spike"));
    assert!(!shader.contains("SPIKE"));
    assert!(shader.contains("return vec4<f32>(tone * (mix(heart, wide, HALO) + wing), 0.0);"));
}

/// A star with no light draws only its core, and the halo of a brighter star reaches as the root
/// of its light: the reach past the core grows by the square root of ten for each decade of light.
#[test]
fn the_halo_reaches_as_the_root_of_the_light() {
    assert_eq!(shine(-100.0).0, CORE_RADIUS);
    let reach = |flux: f32| shine(flux).0 / CORE_RADIUS - 1.0;
    let ratio = reach(-1.0) / reach(-2.0);
    assert!((ratio - 10f32.sqrt()).abs() < 1e-3, "{ratio}");
    assert!((reach(-2.0) - 0.4).abs() < 1e-6);
}

/// The shader draws the same core, halo and gain as the sky is built with: `starfield.wesl`
/// repeats the rule of [`shine`].
#[test]
fn the_shader_repeats_the_halo_and_the_gain() {
    let shader = include_str!("../starfield.wesl");
    assert!(shader.contains("let lin = pow(10.0, flux);"));
    assert!(shader.contains("let spread = clamp(1.0 + HALO_GAIN * sqrt(lin), 1.0, HALO_MOST);"));
    assert!(shader.contains(concat!(
        "let gain = clamp(GAIN_FLOOR + (GAIN_CEIL - GAIN_FLOOR) * (flux - STAR_FAINT) / STAR_SPAN, ",
        "GAIN_FLOOR, GAIN_CEIL);"
    )));
    assert!(shader.contains("return vec2<f32>(CORE_RADIUS * spread, gain);"));
}
