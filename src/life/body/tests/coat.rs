//! Tests of Murray's coat rules: a tail and a lower leg wear rings whatever the body wears, they turn
//! from the body pattern without a seam, a thin part too short for rings is plain, and so are the
//! smallest and the largest animals.

use bevy::math::Vec3;

use super::fine::quadruped;
use super::rig::bone;
use crate::life::body::fine::Look;
use crate::life::body::fine::zone::{Bone, Genes, Motif, Spot, marked};
use crate::life::body::{PartKind, ShapeKind};
use crate::life::{Guild, Species};

/// Returns the coat genes of a grazing quadruped wearing `motif`, with a repeat of 10 cm.
fn genes(motif: Motif) -> Genes {
    let mut genes = Genes::of(&Look::of(&quadruped(Guild::Grazer)));
    genes.motif = motif;
    genes.grain = 0.1;
    genes
}

/// Returns eight spots around the axis of `bone`, `along` its length.
fn around(bone: &Bone, along: f32) -> [Spot; 8] {
    std::array::from_fn(|k| {
        let turn = k as f32 * std::f32::consts::TAU / 8.0;
        let normal = Vec3::new(turn.cos(), 0.0, turn.sin());
        Spot {
            at: bone.rest.0 + Vec3::new(0.0, -along * bone.size.y, 0.0) + 0.05 * normal,
            normal,
            part: 0,
            along,
        }
    })
}

/// Returns the least and the most share of the mark colour around `bone`, `along` its length.
fn spread(genes: &Genes, bone: &Bone, along: f32) -> (f32, f32) {
    let shares = around(bone, along).map(|spot| marked(genes, bone, &spot));
    (
        shares.into_iter().fold(1.0, f32::min),
        shares.into_iter().fold(0.0, f32::max),
    )
}

#[test]
fn a_tail_and_a_lower_leg_wear_rings_whatever_the_body_wears() {
    let tail = bone(PartKind::Tail, Some((3, 4)));
    let shin = bone(PartKind::Shin, None);
    for motif in [
        Motif::Spots,
        Motif::Rosettes,
        Motif::Stripes,
        Motif::Blotches,
    ] {
        let genes = genes(motif);
        for (thin, along) in [(&tail, 0.1), (&tail, 0.6), (&shin, 0.3), (&shin, 0.8)] {
            let (least, most) = spread(&genes, thin, along);
            assert!(
                most - least < 1e-5,
                "{motif:?} {:?} at {along}: not a ring",
                thin.kind
            );
        }
        let shares: Vec<f32> = (0..=40)
            .map(|k| spread(&genes, &tail, k as f32 / 40.0).0)
            .collect();
        let ringed = shares.iter().any(|&s| s > 0.9) && shares.iter().any(|&s| s < 0.1);
        assert!(ringed, "{motif:?}: a long tail has no rings");
    }
}

#[test]
fn a_tail_turns_from_the_body_pattern_without_a_seam() {
    let root = bone(PartKind::Tail, Some((0, 4)));
    let torso = Bone {
        kind: PartKind::Torso,
        shape: ShapeKind::Ball,
        tail: None,
        ..root
    };
    for motif in [Motif::Spots, Motif::Stripes, Motif::Plain] {
        let genes = genes(motif);
        for spot in around(&root, 0.0) {
            let seam = marked(&genes, &root, &spot) - marked(&genes, &torso, &spot);
            assert!(
                seam.abs() < 1e-6,
                "{motif:?}: the tail root breaks the pattern"
            );
        }
    }
}

#[test]
fn a_thin_part_too_short_for_rings_or_on_a_plain_animal_is_plain() {
    let tail = bone(PartKind::Tail, Some((3, 4)));
    let plain = genes(Motif::Plain);
    let mut coarse = genes(Motif::Spots);
    coarse.grain = 1.5;
    for genes in [plain, coarse] {
        for along in [0.0, 0.3, 0.7, 1.0] {
            let (_, most) = spread(&genes, &tail, along);
            assert!(
                most < 1e-6,
                "{:?}: a mark {most} on a plain tail",
                genes.motif
            );
        }
    }
}

#[test]
fn the_smallest_and_the_largest_animals_are_plain() {
    let motif = |species: &Species| Genes::of(&Look::of(species)).motif;
    let mid = quadruped(Guild::Grazer);
    assert_ne!(
        motif(&mid),
        Motif::Plain,
        "an 80 kg grazer wears its stripes"
    );
    let (mut mouse, mut giant, mut short) = (mid.clone(), mid.clone(), mid.clone());
    mouse.history.mass = 0.2;
    giant.history.mass = 5000.0;
    short.body.length = 0.3;
    for (name, species) in [("mouse", mouse), ("giant", giant), ("short", short)] {
        assert_eq!(motif(&species), Motif::Plain, "the {name} is patterned");
    }
}
