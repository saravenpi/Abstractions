//! Tests of the paint by region: the belly is paler than the back, and darker on a strongly defended
//! species; a pattern runs on across the joints; points grow on cold worlds; the throat is pale; and
//! every paint of every body is a colour in range with a covering.

use bevy::math::Vec3;

use super::every;
use super::fine::{quadruped, species};
use super::rig::{STEP, spot, value};
use crate::life::body::fine::zone::{Genes, Spot, paint};
use crate::life::body::fine::{Cover, Look, wear};
use crate::life::body::{Feature, FeatureKind, PartKind};
use crate::life::{Guild, Reaction, Species};

/// Returns the mean value of the back and of the belly of the trunk of `species`, over its length.
fn sides(species: &Species) -> (f32, f32) {
    let (look, size) = (Look::of(species), species.body.parts[0].size);
    let mean = |up: f32| {
        let values = (0..17).map(|k| {
            let off = Vec3::new(
                0.3 * size.x,
                0.4 * up * size.y,
                (k as f32 / 16.0 - 0.5) * size.z,
            );
            let facing = Vec3::new(0.6, 0.8 * up, 0.0);
            value(paint(&look, &spot(species, 0, (off, facing), 0.5)).colour)
        });
        values.sum::<f32>() / 17.0
    };
    (mean(1.0), mean(-1.0))
}

/// Returns how far apart, per channel, the paint of a point on the side of the joint of part `index`
/// of `species` is when it follows the part and when it follows its parent; nothing for a part that is
/// not a link of the trunk, the neck or the tail hung on another of the same tissue and covering. A
/// feather plume of bone on the tail tip is a tail part too, but another material, so it may differ.
fn seam(species: &Species, index: usize) -> Option<f32> {
    let parts = &species.body.parts;
    let parent = usize::from(parts[index].parent?);
    let trunk = |kind: PartKind| {
        matches!(
            kind,
            PartKind::Torso | PartKind::Pelvis | PartKind::Neck | PartKind::Tail
        )
    };
    let alike = parts[index].tissue == parts[parent].tissue
        && wear(species, index) == wear(species, parent);
    if !(alike && trunk(parts[index].kind) && trunk(parts[parent].kind)) {
        return None;
    }
    let look = Look::of(species);
    let child = spot(species, index, (Vec3::new(0.1, 0.02, 0.01), Vec3::X), 0.0);
    let held = Spot {
        part: parent as u8,
        along: 1.0,
        ..child
    };
    let (a, b) = (paint(&look, &child).colour, paint(&look, &held).colour);
    Some(
        a.iter()
            .zip(b)
            .map(|(x, y)| (x - y).abs())
            .fold(0.0, f32::max),
    )
}

/// Checks that every part of `species`, facing every way, at its socket, middle and tip, paints a
/// colour in range and a covering that exists.
fn in_range(species: &Species) {
    let look = Look::of(species);
    let normals = [
        Vec3::X,
        Vec3::NEG_X,
        Vec3::Y,
        Vec3::NEG_Y,
        Vec3::Z,
        Vec3::NEG_Z,
    ];
    for part in 0..species.body.parts.len() {
        for (normal, along) in normals
            .into_iter()
            .flat_map(|n| [(n, 0.0), (n, 0.5), (n, 1.0)])
        {
            let painted = paint(&look, &spot(species, part, (Vec3::ZERO, normal), along));
            let fine = painted
                .colour
                .iter()
                .all(|c| c.is_finite() && (0.0..=1.0).contains(c));
            assert!(fine, "part {part}: {painted:?}");
            assert!(usize::from(painted.finish) < Cover::ALL.len());
        }
    }
}

#[test]
fn the_belly_is_paler_than_the_back_and_darker_on_a_strongly_defended_species() {
    for guild in [Guild::Grazer, Guild::Hunter, Guild::Filter] {
        let (back, belly) = sides(&quadruped(guild));
        assert!(
            belly >= (1.0 + STEP) * back,
            "{guild:?}: back {back}, belly {belly}"
        );
    }
    let mut armed = quadruped(Guild::Hunter);
    armed.tissues[2].reaction = Reaction::Venom;
    armed.body.features.push(Feature {
        kind: FeatureKind::Spike,
        size: 0.3,
        tissue: 1,
    });
    assert!(Genes::of(&Look::of(&armed)).defended);
    let (back, belly) = sides(&armed);
    assert!(
        back >= (1.0 + STEP) * belly,
        "reversed: back {back}, belly {belly}"
    );
}

#[test]
fn a_pattern_runs_on_across_the_joints() {
    let species = quadruped(Guild::Grazer);
    let seams: Vec<f32> = (0..species.body.parts.len())
        .filter_map(|i| seam(&species, i))
        .collect();
    assert!(
        !seams.is_empty(),
        "a quadruped has a neck or a tail on its trunk"
    );
    assert!(
        seams.iter().all(|&off| off < 1e-5),
        "the coat restarts at a joint: {seams:?}"
    );
}

#[test]
fn points_grow_on_cold_worlds() {
    let mut cold = quadruped(Guild::Grazer);
    cold.tolerance.cold = 210.0;
    let warm = quadruped(Guild::Grazer);
    let points = |s: &Species| Genes::of(&Look::of(s)).points.abs();
    let (chill, mild) = (points(&cold), points(&warm));
    assert!(chill > mild + 0.2, "points {chill} cold, {mild} warm");
    let look = Look::of(&cold);
    let find = |kind: PartKind| cold.body.parts.iter().position(|p| p.kind == kind);
    let foot = find(PartKind::Foot)
        .or(find(PartKind::Shin))
        .expect("a foot");
    let thigh = find(PartKind::Thigh).expect("a thigh");
    let out = (Vec3::ZERO, Vec3::X * f32::from(cold.body.parts[thigh].side));
    let toe = spot(&cold, foot, out, 0.9);
    let leg = Spot {
        part: thigh as u8,
        along: 0.3,
        ..toe
    };
    let (toe, leg) = (
        value(paint(&look, &toe).colour),
        value(paint(&look, &leg).colour),
    );
    assert!(
        (toe - leg).abs() >= STEP * toe.min(leg),
        "points {toe} on a leg {leg}"
    );
}

#[test]
fn the_throat_is_pale() {
    let species = quadruped(Guild::Grazer);
    let look = Look::of(&species);
    let find = |kind: PartKind| species.body.parts.iter().position(|p| p.kind == kind);
    let neck = find(PartKind::Neck)
        .or(find(PartKind::Head))
        .expect("a neck or a head");
    let under = value(paint(&look, &spot(&species, neck, (Vec3::ZERO, Vec3::NEG_Y), 0.5)).colour);
    let side = value(paint(&look, &spot(&species, neck, (Vec3::ZERO, Vec3::X), 0.5)).colour);
    assert!(under >= (1.0 + STEP) * side, "throat {under}, side {side}");
}

#[test]
fn every_paint_is_a_colour_in_range_with_a_covering() {
    let mut index = 0;
    every(|body, _, role| {
        index += 1;
        if index % 16 == 0 {
            in_range(&species(body, role, index % 97));
        }
    });
}
