//! Tests of the lay of a hide: a feature grows with the body and stays readable, the number a point
//! carries reads back, the pattern is the body at rest on a plain covering, runs on across every
//! joint and stretches along the bone.

use bevy::math::Vec3;

use super::lay::{Lay, crease, feature, pack};
use super::tune::{CREASE_LOW, CREASE_SPAN, FEATURE, FEWEST, FINEST, REFERENCE};
use super::warp::warp;
use crate::fauna::rig::planet;
use crate::life::Species;
use crate::life::body::fine::Cover;
use crate::life::body::frames;

/// Returns the species of the test planet that have a body.
pub(super) fn bodied() -> Vec<Species> {
    let (_, _, life) = planet(true);
    let life = life.expect("the test planet is alive");
    let all = life.species.into_iter();
    all.filter(|s| !s.body.parts.is_empty()).collect()
}

#[test]
fn a_feature_grows_with_the_body_and_stays_readable() {
    assert!((feature(REFERENCE) - FEATURE).abs() < 1e-6);
    assert!((0.04..=0.08).contains(&feature(2.0)), "{}", feature(2.0));
    let lengths: Vec<f32> = (1..=200).map(|i| 0.1 * i as f32).collect();
    for pair in lengths.windows(2) {
        assert!(
            feature(pair[1]) >= feature(pair[0]),
            "shrinks at {}",
            pair[1]
        );
    }
    for &length in lengths.iter().filter(|l| **l >= FINEST * FEWEST) {
        assert!(feature(length) >= FINEST, "{length} m: {}", feature(length));
    }
    for &length in lengths.iter().filter(|l| **l < FINEST * FEWEST) {
        let most = length / FEWEST;
        assert!(feature(length) <= most + 1e-6, "{length} m holds too few");
    }
    let giant = feature(12.0) / feature(2.0);
    assert!(
        giant > 1.5 && giant < 6.0,
        "a giant has {giant} times the feature"
    );
}

#[test]
fn the_number_of_a_point_reads_back_as_the_shader_reads_it() {
    for (metres, fold) in [(0.03, 0.0), (0.06, 0.5), (0.211, 1.0), (0.0004, 0.3)] {
        let mark = pack(metres, fold);
        let millimetres = (metres * 1000.0_f32).round().max(1.0);
        assert_eq!(mark.floor(), millimetres, "{metres} m");
        let read = (mark.fract() - CREASE_LOW) / CREASE_SPAN;
        assert!((read - fold).abs() < 1e-3, "crease {fold} reads {read}");
    }
    assert_eq!(crease(&[1.0, 0.0, 0.0, 0.0]), 0.0);
    assert_eq!(crease(&[0.5, 0.5, 0.0, 0.0]), 1.0);
    assert!(crease(&[0.8, 0.2, 0.0, 0.0]) > 0.0 && crease(&[0.8, 0.2, 0.0, 0.0]) < 1.0);
}

#[test]
fn a_plain_covering_lays_the_body_at_rest() {
    for species in bodied() {
        let lay = Lay::of(&species.body, Cover::Shell);
        assert!((lay.feature - feature(species.body.length)).abs() < 1e-6);
        let whole = [1.0, 0.0, 0.0, 0.0];
        for (part, at) in [Vec3::ZERO, Vec3::new(0.3, -0.2, 0.7)]
            .into_iter()
            .enumerate()
        {
            let own = [part.min(species.body.parts.len() - 1) as u16; 4];
            let back = lay.at(at, &own, &whole) * lay.feature;
            assert!(
                back.distance(at) < 1e-4,
                "{}: {back} for {at}",
                species.name
            );
        }
    }
}

/// Returns the widest gap, in features, between where a part of `species` and its parent put the
/// socket of the part in the pattern of `cover`.
fn gap(species: &Species, cover: Cover) -> f32 {
    let parts = &species.body.parts;
    let (rest, whole) = (frames(parts), [1.0, 0.0, 0.0, 0.0]);
    let lay = Lay::of(&species.body, cover);
    let jointed = parts
        .iter()
        .enumerate()
        .filter_map(|(i, p)| Some((i, p.parent?)));
    let gaps = jointed.map(|(index, parent)| {
        let own = lay.at(rest[index].0, &[index as u16; 4], &whole);
        own.distance(lay.at(rest[index].0, &[u16::from(parent); 4], &whole))
    });
    gaps.fold(0.0, f32::max)
}

#[test]
fn the_pattern_runs_on_across_every_joint() {
    for species in bodied() {
        for cover in [Cover::Fur, Cover::Scales, Cover::Skin] {
            let widest = gap(&species, cover);
            assert!(widest < 1e-2, "{} {cover:?}: {widest}", species.name);
        }
    }
}

#[test]
fn fur_lies_along_the_bone_of_its_part() {
    for species in bodied() {
        let parts = &species.body.parts;
        let lay = Lay::of(&species.body, Cover::Fur);
        let (origin, turn) = frames(parts)[0];
        let bone = match parts[0].shape.hangs() {
            true => turn * Vec3::NEG_Y,
            false => turn * Vec3::Z,
        };
        let (run, fine) = warp(Cover::Fur, parts[0].kind);
        assert!(run > 1.0, "a lock is longer than wide");
        let (own, whole) = ([0u16; 4], [1.0, 0.0, 0.0, 0.0]);
        let from = lay.at(origin, &own, &whole);
        let along = lay.at(origin + bone, &own, &whole).distance(from) * lay.feature;
        let across = lay.at(origin + bone.any_orthonormal_vector(), &own, &whole);
        let across = across.distance(from) * lay.feature;
        assert!(
            (along - fine / run).abs() < 1e-3,
            "{}: {along}",
            species.name
        );
        assert!((across - fine).abs() < 1e-3, "{}: {across}", species.name);
    }
}
