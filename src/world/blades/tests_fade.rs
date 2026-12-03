//! Tests of the fade of the blades with the distance: no blade pops in or out, the bands nest, the blades take
//! on the look of the ground before they go, and the shader draws with the numbers the tiles are planned with.

use super::fade::{grown, kept, merged, ranks, reach, shade};
use super::tune::{BANDS, BLEND_FROM, BLEND_TO, Density, END, FADE, REACH, SHORT, SOFT};
use crate::settings::GrassDensity;

/// A blade has merged into the ground before it starts to shrink away.
const _: () = assert!(BLEND_TO <= END - FADE);

/// Most a blade may change in height, as a share of its full height, for one centimetre of distance.
const STEP: f32 = 0.02;

/// The shader of the blades.
const SHADER: &str = include_str!("blades.wesl");

/// The shader of the ground.
const GROUND: &str = include_str!("../ground.wesl");

/// Returns the value of the `f32` constant `name` of the shader `text`.
fn constant(text: &str, name: &str) -> f32 {
    let line = format!("const {name}: f32 = ");
    let start = text
        .find(&line)
        .unwrap_or_else(|| panic!("no {name} in the shader"))
        + line.len();
    let rest = &text[start..];
    rest[..rest.find(';').expect("a semicolon")]
        .parse()
        .expect("a number")
}

/// Returns the density of every step of the setting.
fn steps() -> [Density; 3] {
    GrassDensity::ALL.map(Density::of)
}

/// Every blade, of any rank on any ground at any density, grows and shrinks with the distance by less than
/// [`STEP`] of its height for each centimetre, from the camera to past the last blade, and none stands past
/// [`END`].
#[test]
fn the_fade_is_continuous() {
    let ranks = (0..100).map(|n| (n as f32 + 0.5) / 100.0);
    let cases = steps().into_iter().flat_map(|density| {
        ranks
            .clone()
            .flat_map(move |rank| [0.25, 0.5, 1.0].map(|thick| (density, rank, thick)))
    });
    for (density, rank, thick) in cases {
        let heights: Vec<f32> = (0..6000)
            .map(|cm| grown(rank, cm as f32 * 0.01, thick, density))
            .collect();
        for (cm, pair) in heights.windows(2).enumerate() {
            let step = (pair[1] - pair[0]).abs();
            assert!(
                step <= STEP,
                "rank {rank} thick {thick} jumps {step} at {cm} cm"
            );
        }
        assert_eq!(grown(rank, END, thick, density), 0.0);
    }
}

/// The share of the blades kept never rises with the distance and is the cap of the density near the camera,
/// and every band reaches no farther than the band before it, the farthest to [`END`], and draws nothing past
/// its reach.
#[test]
fn the_bands_nest() {
    for density in steps() {
        assert_eq!(kept(1.0, density), density.cap);
        let shares: Vec<f32> = (0..500).map(|n| kept(n as f32 * 0.1, density)).collect();
        assert!(shares.windows(2).all(|p| p[1] <= p[0]));
        assert_eq!(reach(0, density), Some(END));
        for band in 1..BANDS.len() {
            assert_eq!(ranks(band).start, ranks(band - 1).end);
            let (near, far) = (reach(band, density), reach(band - 1, density));
            assert!(near.unwrap_or(0.0) <= far.unwrap_or(0.0), "band {band}");
            let past = near.map_or(0.0, |r| r + 0.01);
            assert_eq!(
                grown(ranks(band).start, past, 1.0, density),
                0.0,
                "band {band}"
            );
        }
    }
}

/// The steps of the setting are 30, 60 and 100 blades a square metre near the camera, each the top of a band,
/// and the bands over the cap of a step are built nowhere.
#[test]
fn the_steps_match_the_bands() {
    for (density, near) in steps().into_iter().zip([0.3, 0.6, 1.0]) {
        assert_eq!(density.cap, near);
        assert!(BANDS.contains(&near));
        let over = (0..BANDS.len()).filter(|band| ranks(*band).start >= near);
        assert!(over.clone().all(|band| reach(band, density).is_none()));
    }
}

/// From where a blade has merged into the ground on, it shows the carpet colour, the colour the ground
/// shader paints under it, at every height and for every clump, and it has merged before it starts to
/// shrink away at the end.
#[test]
fn near_and_far_agree_at_the_fade() {
    for distance in [BLEND_TO, BLEND_TO + 2.0, END - FADE, END - 1.0] {
        assert_eq!(merged(distance), 1.0);
        for t in [0.0, 0.3, 0.75, 1.0] {
            for seed in [0.1, 0.5, 0.9] {
                let gain = shade(t, distance, seed);
                assert!((gain - 1.0).abs() < 1e-6, "{gain} at {distance} m, t {t}");
            }
        }
    }
    let near = shade(0.0, 1.0, 0.5);
    assert!(near < 0.6, "the root near the camera is shaded {near}");
}

/// The shader fades the blades with the numbers of `tune.rs`, and levels their normal as the ground does.
#[test]
fn the_shader_fades_as_the_tiles_plan() {
    for (name, value) in [
        ("REACH", REACH),
        ("END", END),
        ("FADE", FADE),
        ("SOFT", SOFT),
        ("SHORT", SHORT),
        ("BLEND_FROM", BLEND_FROM),
        ("BLEND_TO", BLEND_TO),
    ] {
        assert_eq!(constant(SHADER, name), value, "{name} of blades.wesl");
    }
    assert_eq!(constant(SHADER, "LEVEL"), constant(GROUND, "SOFT"));
}

/// The turf shader reads the gusts from the texel the blades write them to, and drifts its tone over the cells
/// the blades bake theirs from.
#[test]
fn the_turf_shader_reads_what_the_blades_write() {
    let turf = include_str!("../turf.wesl");
    let at = format!("const GUST_AT: i32 = {};", crate::world::ground::GUST_AT);
    assert!(turf.contains(&at), "turf.wesl lacks {at}");
    assert_eq!(constant(turf, "DRIFT"), super::colour::DRIFT);
}
