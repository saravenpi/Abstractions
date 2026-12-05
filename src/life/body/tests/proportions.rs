//! Tests of the proportions of four-legged skeletons: a chest deeper than wide on three-bone legs,
//! and a posture that straightens with mass.

use super::{PLANET, kind, world};
use crate::life::body::tune::{CROUCH, UPRIGHT};
use crate::life::body::{Body, build};
use crate::life::{Guild, Habitat, Plan};

/// Four-legged mammal archetypes with a deep chest: grazer, titan, charger, behemoth, brute, deer.
const DEEP: [u8; 6] = [0, 1, 4, 7, 10, 12];

/// Returns skeletal archetype `archetype` of a grazer of `mass` kilograms at home, built from `seed`.
fn grown(archetype: u8, mass: f32, seed: u64) -> Body {
    let (role, history) = kind(Guild::Grazer, Habitat::Ground, mass);
    build(
        (PLANET, seed),
        (Plan::Skeletal, archetype),
        &role,
        &history,
        &world(1.0, 1.0, 288.0),
    )
}

/// The torso of every deep-chested four-legged archetype is deeper than wide, and each of its four
/// legs has three bones: thigh, shin and cannon.
#[test]
fn quadrupeds_have_deep_chests_on_three_bone_legs() {
    for archetype in DEEP {
        for seed in 0..8 {
            let body = grown(archetype, 80.0, seed);
            let chest = body.parts[0].size;
            assert!(
                chest.y > chest.x,
                "archetype {archetype} seed {seed}: chest {chest}"
            );
            assert_eq!(body.legs.len(), 4, "archetype {archetype} seed {seed}");
            assert!(
                body.legs.iter().all(|leg| leg.bones.len() == 3),
                "archetype {archetype} seed {seed}"
            );
        }
    }
}

/// A grazer of 1 kg stands on more bent legs than one of 400 kg, both inside the posture range.
#[test]
fn larger_grazers_stand_straighter() {
    let stand = |mass: f32| {
        let body = grown(0, mass, 3);
        body.height / body.legs[0].lengths.iter().sum::<f32>()
    };
    let (small, large) = (stand(1.0), stand(400.0));
    assert!(small < large, "{small} against {large}");
    for share in [small, large] {
        assert!((CROUCH - 1e-4..=UPRIGHT + 1e-4).contains(&share), "{share}");
    }
}
