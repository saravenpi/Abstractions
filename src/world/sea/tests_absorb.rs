//! Tests of the colour of water over its bed: light dies by Beer-Lambert channel by channel, the flat sea of
//! the coarse mesh lies deep enough to be the deep colour, the waterline fades in without a step, and the
//! shaders hold the numbers of `tune.rs`.

use bevy::math::Vec3;

use super::*;
use crate::world::sea::blend::{TURN_END, smooth};
use crate::world::sea::follow::HANDOVER;
use crate::world::sea::tune::{BED, EDGE, PAINT_START, WET_DARK, WET_FLOOR, WET_HEIGHT};

/// The shader of the sea from any distance.
const OFFING: &str = include_str!("offing.wesl");

/// The shader of the near sea.
const WATER: &str = include_str!("water.wesl");

/// The style of the terrain meshes, which sets how deep the coarse mesh draws its flat sea.
const STYLE: &str = include_str!("../mesh/style.rs");

/// Returns the metres under sea level the coarse mesh draws its flat sea, read from `style.rs`.
fn sea_drop() -> f32 {
    let line = STYLE
        .lines()
        .find(|line| line.contains("const SEA_DROP: f32 ="));
    let value = line.and_then(|line| line.split('=').nth(1)).unwrap_or("");
    value
        .trim()
        .trim_end_matches(';')
        .parse()
        .unwrap_or(f32::NAN)
}

/// Each channel keeps `exp(-k path)` of the light of the bed, the path crosses the water down and back up,
/// and every channel only loses light as the water deepens, red fastest.
#[test]
fn light_dies_by_beer_lambert_per_channel() {
    let water = Liquid::WATER;
    assert_eq!(path(2.0, 1.0), 4.0);
    assert!(path(2.0, 0.0) > 4.0 && path(2.0, 0.0) <= 2.0 * 3.0);
    let mut last = Vec3::ONE;
    for step in 1..=240 {
        let depth = step as f32 * 0.05;
        let kept = through(&water, path(depth, 1.0));
        let beer = Vec3::new(
            (-EXTINCTION.x * 2.0 * depth).exp(),
            (-EXTINCTION.y * 2.0 * depth).exp(),
            (-EXTINCTION.z * 2.0 * depth).exp(),
        );
        assert!(
            (kept - beer).abs().max_element() < 1.0e-6,
            "{depth}: {kept}"
        );
        assert!(kept.cmple(last).all(), "{depth}: {kept} after {last}");
        assert!(kept.x <= kept.y && kept.x <= kept.z, "{depth}: {kept}");
        last = kept;
    }
    assert_eq!(
        through(
            &Liquid {
                cover: 1.0,
                ..water
            },
            0.5
        ),
        Vec3::ZERO
    );
}

/// A bed right under the surface shows as it is, and deep water is the deep colour of its liquid whatever
/// lies under it. Between, the colour moves away from the bed without a jump.
#[test]
fn shallow_water_shows_its_bed_and_deep_water_its_own_colour() {
    let water = Liquid::WATER;
    let sand = Vec3::new(0.45, 0.38, 0.26);
    assert_eq!(under(sand, 0.0, &water), sand);
    for bed in [Vec3::ZERO, sand, Vec3::ONE] {
        let deep = under(bed, 40.0, &water);
        assert!(
            (deep - water.deep).abs().max_element() < 1.0e-3,
            "{bed}: {deep}"
        );
    }
    let colours: Vec<Vec3> = (0..=400)
        .map(|step| under(sand, step as f32 * 0.01, &water))
        .collect();
    let jump = colours
        .windows(2)
        .map(|pair| (pair[1] - pair[0]).abs().max_element())
        .fold(0.0, f32::max);
    assert!(jump < 0.01, "{jump}");
    let shallow = under(sand, 1.0, &water);
    assert!(
        shallow.y > shallow.x && shallow.z > 0.5 * shallow.y,
        "{shallow}"
    );
}

/// The coarse mesh draws its flat sea so deep that the water over it is the deep colour: what the mesh
/// draws there, a flat floor or the true bed, does not show, so no ring marks where the floor starts. The
/// near sea caps its water at the same depth and trusts the height model beyond it.
#[test]
fn the_flat_sea_of_the_coarse_mesh_reads_deep() {
    let drop = sea_drop();
    assert_eq!(drop, 12.0);
    let kept = through(&Liquid::WATER, path(drop, 1.0));
    assert!(kept.max_element() < 0.025, "{kept}");
    for line in [
        format!("const DEEP: f32 = {drop:?};"),
        format!("const SOUND_END: f32 = {drop:?};"),
    ] {
        assert!(WATER.contains(&line), "{line}");
    }
}

/// The water fades in from the waterline with no step: across a shore that sinks a millimetre a pixel, or
/// a metre a pixel, no pixel differs from the next by more than a small share.
#[test]
fn the_waterline_fades_in_without_a_step() {
    let edge = |depth: f32, width: f32| smooth(0.0, width.max(EDGE), depth);
    for width in [0.001, 0.05, 0.3, 1.0] {
        let shares: Vec<f32> = (0..=2000)
            .map(|pixel| edge(pixel as f32 * width, width))
            .collect();
        assert_eq!(shares[0], 0.0);
        assert_eq!(shares.last().copied(), Some(1.0));
        let step = shares
            .windows(2)
            .map(|pair| (pair[1] - pair[0]).abs())
            .fold(0.0, f32::max);
        let pixels = width.max(EDGE) / width;
        assert!(step <= 1.5 / pixels + 1.0e-4, "{width}: {step}");
    }
    let wet = |height: f32| {
        (1.0 - smooth(0.0, WET_HEIGHT, height)) * smooth(-WET_FLOOR - 0.5, -WET_FLOOR, height)
    };
    let dark = |height: f32| 1.0 + (WET_DARK - 1.0) * wet(height);
    assert_eq!((dark(1.0), dark(-0.5), dark(-5.0)), (1.0, WET_DARK, 1.0));
    let steps = (0..=600).map(|cm| dark(cm as f32 * 0.01 - 3.0));
    let shades: Vec<f32> = steps.collect();
    assert!(
        shades
            .windows(2)
            .all(|pair| (pair[1] - pair[0]).abs() < 0.02)
    );
}

/// The shaders hold the numbers of `tune.rs`, and the terrain paints all of the sea before the near sea
/// starts to fade out.
#[test]
fn the_shaders_hold_the_numbers_of_the_tune() {
    let vec = |v: Vec3| format!("vec3<f32>({:?}, {:?}, {:?})", v.x, v.y, v.z);
    let lines = [
        format!("const OFFING_EXTINCTION: vec3<f32> = {};", vec(EXTINCTION)),
        format!("const OFFING_IOR: f32 = {IOR:?};"),
        format!("const OFFING_SCATTER_RATE: f32 = {SCATTER_RATE:?};"),
        format!("const OFFING_EDGE: f32 = {EDGE:?};"),
        format!("const OFFING_WET_HEIGHT: f32 = {WET_HEIGHT:?};"),
        format!("const OFFING_WET_FLOOR: f32 = {WET_FLOOR:?};"),
        format!("const OFFING_WET_DARK: f32 = {WET_DARK:?};"),
        format!("const OFFING_PAINT_START: f32 = {PAINT_START:?};"),
        format!("const OFFING_HANDOVER: f32 = {HANDOVER:?};"),
        format!("const OFFING_HAND_SOFT: f32 = {TURN_END:?};"),
    ];
    for line in &lines {
        assert!(OFFING.contains(line.as_str()), "{line}");
    }
    let bed = format!("const BED: vec3<f32> = {};", vec(BED));
    assert!(WATER.contains(&bed), "{bed}");
    assert!(WATER.contains(&format!("const HAND_SOFT: f32 = {TURN_END:?};")));
    const { assert!(PAINT_START < TURN_END) };
}
