//! Tests of the size of heads and eyes: a head is as long against its trunk as the heads of the real
//! animals its build is read as, and an eye is large enough against its head to be seen from afar and
//! never as large as an infant's.
//!
//! Head lengths of real animals over their trunk, shoulder point to buttock, are estimates read off
//! side views: a horse about 0.4, a wolf 0.35 to 0.4, a cat and a bear about 0.3, a cow about 0.33, a
//! crocodile 0.25 to 0.3 of its trunk for the skull alone and more with its long snout. The builds
//! here carry them a little larger than life, so a head still reads on an animal 100 pixels tall.

use super::{every, kind, world};
use crate::life::body::{Body, Part, PartKind, build};
use crate::life::{Guild, Habitat, Plan};

/// Least and most length of the head over the length of the trunk on a grazer of 80 kg, for each
/// skeletal archetype with a walking vertebrate build: the plain share of its builder, the spread of
/// the muzzle from one species to the next and that of the trunk.
const HEADS: [(u8, f32, f32); 12] = [
    (0, 0.34, 0.56),
    (1, 0.37, 0.6),
    (2, 0.42, 0.62),
    (4, 0.42, 0.66),
    (5, 0.5, 0.75),
    (6, 0.34, 0.55),
    (7, 0.3, 0.48),
    (8, 0.4, 0.64),
    (9, 0.27, 0.43),
    (10, 0.37, 0.59),
    (11, 0.27, 0.43),
    (12, 0.4, 0.6),
];

/// Least and most length of the head of any vertebrate over the length of its trunk: over the nub of
/// a fifth of the trunk heads were drawn as, under a head as long as the trunk.
const ANY: (f32, f32) = (0.2, 0.85);

/// Least and most width of an eye over the height of its head.
const EYES: (f32, f32) = (0.22, 0.4);

/// Most width of an eye over the width of its head: a narrow head holds a smaller eye.
const NARROW: f32 = 0.6;

/// Last skeletal archetype with a vertebrate build: the deer.
const VERTEBRATES: u8 = 12;

/// Returns the head of `body` and its index, or nothing when it has none.
fn head(body: &Body) -> Option<(usize, &Part)> {
    let index = body.parts.iter().position(|p| p.kind == PartKind::Head)?;
    Some((index, &body.parts[index]))
}

/// Returns the length of the head of `body` over the length of its trunk.
fn share(body: &Body) -> Option<f32> {
    let (_, skull) = head(body)?;
    Some(skull.size.z / body.parts[0].size.z.max(1e-4))
}

/// The head of each walking vertebrate build is as long against its trunk as its kin's.
#[test]
fn a_head_is_as_long_against_its_trunk_as_its_kin() {
    let (role, history) = kind(Guild::Grazer, Habitat::Ground, 80.0);
    let w = world(1.0, 1.0, 288.0);
    for (archetype, least, most) in HEADS {
        for seed in 0..12 {
            let body = build(seed, (Plan::Skeletal, archetype), &role, &history, &w);
            let long = share(&body).expect("a vertebrate has a head");
            assert!(
                (least..=most).contains(&long),
                "archetype {archetype} seed {seed}: head {long} of the trunk"
            );
        }
    }
}

/// No vertebrate of any guild, mass or world carries a head under a fifth of its trunk.
#[test]
fn no_vertebrate_carries_a_nub_for_a_head() {
    let mut heads = 0;
    every(|body, form, role| {
        if form.0 != Plan::Skeletal || form.1 > VERTEBRATES {
            return;
        }
        let long = share(body).expect("a vertebrate has a head");
        assert!(
            (ANY.0..=ANY.1).contains(&long),
            "{form:?} {:?}: head {long} of the trunk",
            role.guild
        );
        heads += 1;
    });
    assert!(heads > 2_000, "only {heads} heads");
}

/// An eye of a skeleton is wide enough against its head to be seen from afar, unless the head is too
/// narrow to hold one that wide, and never as wide as an infant's.
#[test]
fn an_eye_is_wide_enough_to_see_and_no_wider_than_an_adult_s() {
    let mut eyes = 0;
    every(|body, form, role| {
        let Some((index, skull)) = head(body).filter(|_| form.0 == Plan::Skeletal) else {
            return;
        };
        let on = |p: &&Part| p.kind == PartKind::Eye && p.parent.map(usize::from) == Some(index);
        let least = EYES.0.min(NARROW * skull.size.x / skull.size.y.max(1e-4));
        for eye in body.parts.iter().filter(on) {
            let wide = eye.size.x / skull.size.y.max(1e-4);
            assert!(
                (least - 1e-3..=EYES.1 + 1e-3).contains(&wide),
                "{form:?} {:?}: an eye {wide} of the head height",
                role.guild
            );
            eyes += 1;
        }
    });
    assert!(eyes > 2_000, "only {eyes} eyes");
}
