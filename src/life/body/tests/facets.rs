//! Tests of the facets of a crystal: a mineral body of one plain colour still shows faces of several
//! tones, paler on top than underneath, the same on both sides of the body.

use std::collections::BTreeSet;

use bevy::math::Vec3;

use super::fine::species;
use super::rig::value;
use super::{PLANET, kind, world};
use crate::life::body::fine::far;
use crate::life::body::{Face, build};
use crate::life::{Guild, Habitat, Pattern, Plan};

/// Least value of the lightest facet of a crystal over the value of its darkest.
const RANGE: f32 = 1.15;

/// Least number of tones a crystal body shows, told apart to a hundredth of the value scale.
const TONES: usize = 4;

/// Calls `check` on the faces of the body of every crystal archetype over eight seeds, painted with
/// plain tissues, and on the value of each face.
fn crystals(check: impl Fn(u8, &[Face], &[f32])) {
    let (role, history) = kind(Guild::Grazer, Habitat::Ground, 80.0);
    let w = world(1.0, 1.0, 288.0);
    for (archetype, seed) in (0..2u8).flat_map(|a| (0..8u64).map(move |s| (a, s))) {
        let body = build(
            (PLANET, seed),
            (Plan::Crystalline, archetype),
            &role,
            &history,
            &w,
        );
        let mut crystal = species(&body, &role, seed as u16);
        for tissue in &mut crystal.tissues {
            tissue.pattern = Pattern::Plain;
        }
        let faces = far(&crystal, 0).expect("a crystal body").faces;
        let values: Vec<f32> = faces.iter().map(|f| value(f.colour)).collect();
        check(archetype, &faces, &values);
    }
}

/// Returns the mean of `values` over the `faces` that look up, or down when `up` is false.
fn mean(faces: &[Face], values: &[f32], up: bool) -> f32 {
    let way = if up { 1.0 } else { -1.0 };
    let side = faces
        .iter()
        .zip(values)
        .filter(|(f, _)| way * f.normal.y > 0.5);
    let side: Vec<f32> = side.map(|(_, v)| *v).collect();
    side.iter().sum::<f32>() / side.len().max(1) as f32
}

/// The body of every crystal shows at least [`TONES`] tones over a range of [`RANGE`], and its faces
/// that look up are paler on average than those that look down.
#[test]
fn the_facets_of_a_crystal_take_tones_of_their_own() {
    crystals(|archetype, faces, values| {
        let low = values.iter().copied().fold(f32::MAX, f32::min);
        let high = values.iter().copied().fold(f32::MIN, f32::max);
        assert!(
            high >= RANGE * low,
            "archetype {archetype}: {low} to {high}"
        );
        let tones: BTreeSet<i32> = values.iter().map(|v| (v * 100.0).round() as i32).collect();
        assert!(tones.len() >= TONES, "archetype {archetype}: {tones:?}");
        let (top, under) = (mean(faces, values, true), mean(faces, values, false));
        assert!(
            top > under,
            "archetype {archetype}: top {top}, underside {under}"
        );
    });
}

/// A facet and its mirror image on the other side of the body take the same tone.
#[test]
fn a_facet_and_its_mirror_image_match() {
    crystals(|archetype, faces, values| {
        for (face, tone) in faces.iter().zip(values) {
            let flip = face.normal * Vec3::new(-1.0, 1.0, 1.0);
            let near = |i: &usize| faces[*i].normal.distance(flip);
            let twin = (0..faces.len()).min_by(|a, b| near(a).total_cmp(&near(b)));
            let other = twin.filter(|i| near(i) < 1e-4).map_or(*tone, |i| values[i]);
            assert!(
                (other - tone).abs() < 1e-4,
                "archetype {archetype}: {face:?}"
            );
        }
    });
}
