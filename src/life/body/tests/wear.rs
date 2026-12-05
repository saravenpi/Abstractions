//! Tests of the weapons, the wear and the membranes of a coat: a weapon is keratin, with a dark tip on
//! a defended species and a worn pale tip on others, scars grow with age and on the largest animal,
//! and a bare fan is a membrane.

use bevy::math::{Quat, Vec3};

use super::fine::quadruped;
use super::rig::{STEP, value};
use crate::life::body::fine::zone::{Bone, Genes, Spot, colour, hsv, keratin, shown, worn};
use crate::life::body::fine::{Cover, Look, wear};
use crate::life::body::{FeatureKind, PartKind, ShapeKind, frame};
use crate::life::{Guild, Reaction, Species};

/// Most display saturation of horn, from 0 grey to 1 a pure hue.
const DULL: f32 = 0.3;

/// Returns the number of points of a grid over both flanks of the trunk of `species` that a scar
/// pales at `age`, against the same animal young.
fn scarred(species: &Species, age: f32) -> usize {
    let look = Look::of(species);
    let (centre, size) = (frame(&species.body.parts, 0).0, species.body.parts[0].size);
    let mut count = 0;
    for k in 0..24 * 24 * 2 {
        let (row, column, side) = ((k / 2) % 24, k / 48, if k % 2 == 0 { 1.0 } else { -1.0 });
        let (u, v) = (row as f32 / 23.0 - 0.5, column as f32 / 23.0 - 0.5);
        let spot = Spot {
            at: centre + Vec3::new(0.5 * side * size.x, u * size.y, 1.2 * v * size.z),
            normal: Vec3::X * side,
            part: 0,
            along: 0.5,
        };
        let (old, young) = (worn(&look, &spot, age), worn(&look, &spot, 0.0));
        count += usize::from(value(old.colour) > value(young.colour) + 0.02);
    }
    count
}

/// Returns the genes of a calm species and of one alike but venomous.
fn kin() -> (Genes, Genes) {
    let mut calm = quadruped(Guild::Grazer);
    calm.body.features.retain(|f| f.kind != FeatureKind::Spike);
    let mut armed = calm.clone();
    armed.tissues[2].reaction = Reaction::Venom;
    (Genes::of(&Look::of(&calm)), Genes::of(&Look::of(&armed)))
}

/// Returns the colour at `along` its length of a horn of the colour `own`, on a species of `genes`.
fn horn(genes: &Genes, own: [f32; 3], along: f32) -> [f32; 3] {
    let bone = Bone {
        kind: PartKind::Horn,
        shape: ShapeKind::Spike,
        side: 1,
        size: Vec3::splat(0.2),
        rest: (Vec3::new(0.1, 1.0, -0.6), Quat::IDENTITY),
        tail: None,
    };
    let spot = Spot {
        at: Vec3::new(0.1, 1.2, -0.6),
        normal: Vec3::Y,
        part: 0,
        along,
    };
    colour(genes, &bone, &spot, (own, Cover::Horn), 0.5)
}

#[test]
fn a_weapon_is_keratin_with_a_dark_tip_when_defended_and_a_worn_one_otherwise() {
    let (calm, armed) = kin();
    assert!(!calm.defended && armed.defended);
    let own = [0.7, 0.62, 0.48];
    for genes in [&calm, &armed] {
        let root = horn(genes, own, 0.0);
        assert_eq!(
            root,
            keratin(own, genes.ground),
            "the root is plain keratin"
        );
        for along in [0.0, 0.5, 1.0] {
            let [_, sat, _] = hsv(shown(horn(genes, own, along)));
            assert!(sat <= DULL, "a horn of saturation {sat} at {along}");
        }
    }
    let (root, tip) = (horn(&armed, own, 0.0), horn(&armed, own, 1.0));
    assert!(
        value(root) >= (1.0 + STEP) * value(tip),
        "the tip {tip:?} of a defended weapon is not darker than its root {root:?}"
    );
    let (root, worn) = (horn(&calm, own, 0.0), horn(&calm, own, 1.0));
    assert!(
        worn.iter().zip(root).all(|(w, r)| *w >= r),
        "a worn tip {worn:?} is darker"
    );
    assert!(value(worn) > value(root), "a worn tip is not paler");
}

#[test]
fn scars_grow_with_age_and_on_the_largest_animal() {
    let hunter = quadruped(Guild::Hunter);
    let (mean, old) = (scarred(&hunter, 0.5), scarred(&hunter, 1.0));
    assert!(old > 0, "an old hunter has no scar");
    assert!(old >= mean, "{old} scarred points old, {mean} at mean age");
    let mut boss = hunter.clone();
    boss.boss = true;
    let crowned = scarred(&boss, 1.0);
    assert!(
        crowned >= old,
        "the largest animal has {crowned}, a hunter {old}"
    );
    assert!(Genes::of(&Look::of(&boss)).wear > Genes::of(&Look::of(&hunter)).wear);
}

#[test]
fn a_bare_fan_is_a_membrane_and_a_furred_one_stays_fur() {
    let mut skinned = quadruped(Guild::Grazer);
    skinned.history.mass = 4000.0;
    let mut furred = quadruped(Guild::Grazer);
    furred.tolerance.cold = 240.0;
    for (mut species, fan) in [(skinned, Cover::Membrane), (furred, Cover::Fur)] {
        let torso = species
            .body
            .parts
            .iter()
            .position(|p| p.kind == PartKind::Torso);
        let torso = torso.expect("a quadruped has a torso");
        species.body.parts[torso].shape = ShapeKind::Fan;
        assert_eq!(wear(&species, torso), Some(fan));
    }
}
