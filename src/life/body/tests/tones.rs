//! Tests of the tones of a coat: marks are a duller relative of the hide (No Man's Sky), countershading
//! stays moderate (Rowland 2009), and points mark the face, the tail tip and the lower legs while the
//! throat is pale.

use bevy::math::Vec3;

use super::fine::quadruped;
use super::rig::{STEP, bone, sides, value};
use crate::life::Guild;
use crate::life::body::PartKind;
use crate::life::body::fine::zone::{Bone, Genes, Spot, colour, saturation};
use crate::life::body::fine::{Cover, Look};

/// Least share the back keeps of the value of the belly: countershading flattens the body and still
/// lets it read.
const MODERATE: f32 = 0.6;

/// Returns the value of the coat of `genes` on `bone` at `along`, facing `normal`, at a place where
/// no scar lies, on an animal too young for scars.
fn tone(genes: &Genes, bone: &Bone, normal: Vec3, along: f32) -> f32 {
    let spot = Spot {
        at: Vec3::new(0.3, 9.0, 9.0),
        normal,
        part: 0,
        along,
    };
    value(colour(genes, bone, &spot, (genes.ground, Cover::Fur), 0.0))
}

#[test]
fn marks_are_a_duller_relative_of_the_hide() {
    let pairs = [
        ([0.74, 0.64, 0.42], [0.8, 0.1, 0.6]),
        ([0.65, 0.11, 0.13], [0.1, 0.48, 0.48]),
        ([0.72, 0.5, 0.16], [0.16, 0.24, 0.68]),
    ];
    let chroma = |c: [f32; 3]| {
        let grey = 0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2];
        Vec3::from_array(c) - Vec3::splat(grey)
    };
    for (ground, accent) in pairs {
        let mut species = quadruped(Guild::Grazer);
        species.tissues[0].colour = ground;
        species.tissues[1].colour = accent;
        let genes = Genes::of(&Look::of(&species));
        let (mark, hide) = (genes.mark, genes.ground);
        assert!(
            saturation(mark) <= saturation(ground) + 1e-4,
            "{mark:?} on {ground:?}"
        );
        let lean = chroma(mark).normalize().dot(chroma(hide).normalize());
        assert!(lean > 0.8, "{mark:?} leaves the hue of {hide:?}: {lean}");
        let (pale, dark) = (value(hide).max(value(mark)), value(hide).min(value(mark)));
        assert!(
            pale >= (1.0 + STEP) * dark,
            "{mark:?} on {hide:?} does not read"
        );
    }
}

#[test]
fn countershading_is_moderate() {
    for guild in [Guild::Grazer, Guild::Hunter, Guild::Filter] {
        let (back, belly) = sides(&quadruped(guild));
        assert!(
            back >= MODERATE * belly,
            "{guild:?}: back {back}, belly {belly}"
        );
        assert!(
            belly >= (1.0 + STEP) * back,
            "{guild:?}: back {back}, belly {belly}"
        );
    }
}

#[test]
fn points_mark_the_face_the_tail_tip_and_the_lower_legs_and_the_throat_is_pale() {
    let mut cold = quadruped(Guild::Grazer);
    cold.tolerance.cold = 210.0;
    let mut genes = Genes::of(&Look::of(&cold));
    genes.mark = genes.ground;
    let side = Vec3::X;
    let flank = tone(&genes, &bone(PartKind::Torso, None), side, 0.5);
    let head = bone(PartKind::Head, None);
    let points = [
        ("face", tone(&genes, &head, side, 0.5)),
        (
            "tail tip",
            tone(&genes, &bone(PartKind::Tail, Some((3, 4))), side, 1.0),
        ),
        (
            "lower leg",
            tone(&genes, &bone(PartKind::Shin, None), side, 0.9),
        ),
    ];
    for (name, point) in points {
        let step = (point - flank).abs();
        assert!(
            step >= STEP * point.min(flank),
            "{name} {point} on a flank {flank}"
        );
    }
    let throat = tone(&genes, &head, Vec3::NEG_Y, 0.5);
    assert!(
        throat >= (1.0 + STEP) * flank,
        "throat {throat}, flank {flank}"
    );
}
