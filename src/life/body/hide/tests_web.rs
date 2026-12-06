//! Tests that the hide grows no web of skin from a lower leg to the trunk: at rest, no point of the
//! near hide of a walking skeleton follows both the last bone of a leg and the torso without also
//! following a bone between them. A point on the short thigh of a sprawling two-bone leg, or on the
//! short forearm of a weasel that lies against its chest, is near both of its joints and the trunk and
//! follows all three: that is the skin of that bone, not a web.
//!
//! A lower leg folded up against the belly of a small crouched animal met the trunk in one surface,
//! and at a trot the edge between a point on the leg and a point on the trunk stretched nine times its
//! length (`fauna::skin::tests::a_trotting_body_bends_its_hide_without_tearing_it`). The builder now
//! keeps the top of every cannon clear under the belly (`skeletal::tune::BELLY`), and a point never
//! shares itself across three joints (`weights`).

use super::{Grain, Hide, shape};
use crate::life::Plan;
use crate::life::body::tests::every;
use crate::life::body::{Body, Locomotion};

/// One walking skeleton in this many grows its hide, to keep the test short.
const EVERY: usize = 12;

/// Least weight of a point on a part for the point to count as following it: a few hundredths of a
/// point move it by less than the hide shows.
const HELD: f32 = 0.1;

/// Returns the bones of `body` between its part `bone` and its torso, the nearest first.
fn between(body: &Body, bone: u8) -> impl Iterator<Item = u8> + '_ {
    let up = |&p: &u8| body.parts[usize::from(p)].parent;
    std::iter::successors(up(&bone), up).take_while(|&p| p != 0)
}

/// Returns the first point of `hide` that follows both the torso of `body` and the last bone of one
/// of its legs and no bone between the two, with the parts it follows and their weights.
fn webbed(body: &Body, hide: &Hide) -> Option<(usize, [u16; 4], [f32; 4])> {
    let ends: Vec<u8> = body
        .legs
        .iter()
        .filter_map(|l| l.bones.last().copied())
        .collect();
    let pairs = hide.joints.iter().zip(&hide.weights).enumerate();
    pairs
        .map(|(i, (joints, weights))| (i, *joints, *weights))
        .find(|(_, joints, weights)| {
            let on = |part: u8| (0..4).any(|s| weights[s] >= HELD && joints[s] == u16::from(part));
            let skips = |&end: &u8| on(end) && between(body, end).all(|p| !on(p));
            on(0) && ends.iter().any(skips)
        })
}

#[test]
fn no_hide_point_webs_a_last_leg_bone_to_the_torso() {
    let (mut seen, mut checked) = (0, 0);
    every(|body, form, _| {
        if form.0 != Plan::Skeletal || body.locomotion != Locomotion::Walk {
            return;
        }
        seen += 1;
        if seen % EVERY != 0 {
            return;
        }
        let Some(hide) = shape(body, Grain::Near, 0) else {
            return;
        };
        let found = webbed(body, &hide);
        assert!(
            found.is_none(),
            "{form:?} {} m long: {found:?}",
            body.length
        );
        checked += 1;
    });
    assert!(checked > 40, "only {checked} hides checked");
}
