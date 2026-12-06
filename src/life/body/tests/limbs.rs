//! Tests of the legs of upright skeletons: a leg thins from its thigh to its cannon by a real margin,
//! the shoulders of a four-legged body stand well ahead of its hips and never where its gait is
//! unsure, and at rest the fore and the hind leg of a side keep clear of each other.

use bevy::math::Vec3;

use super::every;
use crate::combat::shape::nearest;
use crate::life::Plan;
use crate::life::body::{Body, Knee, Leg, frames};

/// Four-legged archetypes on three-bone legs: grazer, titan, charger, behemoth, weasel, brute, deer.
const FOUR: [u8; 7] = [0, 1, 4, 7, 9, 10, 12];

/// Least width of a thigh over the width of its cannon, from side to side.
const THIGH: f32 = 2.5;

/// Least width of a forearm or a gaskin over the width of its cannon, from side to side.
const SHIN: f32 = 1.6;

/// Least width of a thigh from front to back over its width from side to side.
const SLAB: f32 = 1.3;

/// Least distance along the body between a shoulder and a hip, in leg lengths.
const APART: f32 = 0.7;

/// Hip heights between which the distance from a shoulder to a hip never falls: under 1 the legs of
/// a side step together, over it they step apart, and a body near it tangles its legs.
const UNSURE: (f32, f32) = (0.95, 1.15);

/// Least air between the fore and the hind leg of a side at rest, in sums of their mean radii.
const CLEAR: f32 = 1.3;

/// Calls `check` on every walking skeleton of the archetypes of [`FOUR`] that stands on four
/// three-bone legs, and returns how many it checked.
fn quadrupeds(mut check: impl FnMut(&Body, u8)) -> usize {
    let mut checked = 0;
    every(|body, form, _| {
        let upright = body.legs.len() == 4 && body.legs.iter().all(|l| l.bones.len() == 3);
        if form.0 == Plan::Skeletal && FOUR.contains(&form.1) && upright {
            check(body, form.1);
            checked += 1;
        }
    });
    checked
}

/// Returns the joints of `leg` of `body` at rest, hip first, and the mean radius of each of its bones.
fn rods(body: &Body, leg: &Leg) -> (Vec<Vec3>, Vec<f32>) {
    let at = frames(&body.parts);
    let bone = |&b: &u8| usize::from(b);
    let mut joints: Vec<Vec3> = leg.bones.iter().map(|b| at[bone(b)].0).collect();
    joints.push(leg.rest);
    let radius = |b: &u8| {
        let part = &body.parts[bone(b)];
        0.25 * part.size.x.min(part.size.z) * (1.0 + part.taper)
    };
    (joints, leg.bones.iter().map(radius).collect())
}

/// Every upright three-bone leg is at least [`THIGH`] times as wide at its thigh and [`SHIN`] times at
/// its shin as at its cannon, and its thigh is a slab, longer from front to back than it is wide.
#[test]
fn a_leg_thins_from_its_thigh_to_its_cannon() {
    let mut legs = 0;
    every(|body, form, _| {
        let upright = |l: &&Leg| l.bones.len() == 3 && l.knee != Knee::Out;
        for leg in body.legs.iter().filter(upright) {
            let size = |k: usize| body.parts[usize::from(leg.bones[k])].size;
            let (thigh, shin, cannon) = (size(0), size(1), size(2));
            assert!(
                thigh.x >= THIGH * cannon.x && shin.x >= SHIN * cannon.x,
                "{form:?}: thigh {} m, shin {} m, cannon {} m wide",
                thigh.x,
                shin.x,
                cannon.x
            );
            assert!(thigh.z >= SLAB * thigh.x, "{form:?}: thigh {thigh}");
            assert!(shin.x.min(shin.z) < thigh.x.min(thigh.z), "{form:?}");
            legs += 1;
        }
    });
    assert!(legs > 4_000, "only {legs} upright legs");
}

/// The shoulders of every four-legged body on three-bone legs stand at least [`APART`] leg lengths
/// ahead of its hips, and never between the hip heights of [`UNSURE`].
#[test]
fn shoulders_stand_well_ahead_of_hips() {
    let checked = quadrupeds(|body, archetype| {
        let at = frames(&body.parts);
        let hip = |leg: &Leg| at[usize::from(leg.bones[0])].0.z;
        let (fore, hind) = (&body.legs[0], &body.legs[2]);
        assert!(fore.rank < hind.rank && fore.side == hind.side);
        let span = hip(hind) - hip(fore);
        let leg: f32 = fore.lengths.iter().sum();
        assert!(
            span >= APART * leg,
            "archetype {archetype}: hips {span} m behind the shoulders on legs of {leg} m"
        );
        let heights = span / body.height.max(1e-4);
        assert!(
            heights <= UNSURE.0 || heights >= UNSURE.1,
            "archetype {archetype}: hips {heights} hip heights behind the shoulders"
        );
    });
    assert!(checked > 1_000, "only {checked} quadrupeds");
}

/// At rest, no bone of a fore leg of a four-legged body comes within [`CLEAR`] times the sum of their
/// radii of a bone of the hind leg of its side: the elbow and the knee point at each other and must
/// not meet.
#[test]
fn fore_and_hind_legs_stand_clear_at_rest() {
    let checked = quadrupeds(|body, archetype| {
        for side in 0..2 {
            let (fore, fat) = rods(body, &body.legs[side]);
            let (hind, thick) = rods(body, &body.legs[2 + side]);
            for (a, b) in (0..3).flat_map(|a| (0..3).map(move |b| (a, b))) {
                let (p, q) = nearest((fore[a], fore[a + 1]), (hind[b], hind[b + 1]));
                let (gap, need) = (p.distance(q), CLEAR * (fat[a] + thick[b]));
                assert!(
                    gap >= need,
                    "archetype {archetype}: fore bone {a} and hind bone {b} {gap} m apart, need {need}"
                );
            }
        }
    });
    assert!(checked > 1_000, "only {checked} quadrupeds");
}
