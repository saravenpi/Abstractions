//! Tests that the hide grows no web of skin from a lower leg to the trunk: at rest, no point of the
//! near hide of a walking skeleton follows both the last bone of a leg and the torso.
//!
//! A lower leg folded up against the belly of a small crouched animal met the trunk in one surface,
//! and at a trot the edge between a point on the leg and a point on the trunk stretched nine times its
//! length (`fauna::skin::tests::a_trotting_body_bends_its_hide_without_tearing_it`). The builder now
//! keeps the top of every cannon clear under the belly (`skeletal::tune::BELLY`), and a point never
//! shares itself across three joints (`weights`).

use super::{Grain, Hide, shape};
use crate::life::Plan;
use crate::life::body::tests::every;
use crate::life::body::{Body, Leg, Locomotion};

/// One walking skeleton in this many grows its hide, to keep the test short.
const EVERY: usize = 12;

/// Returns the first point of `hide` that follows both the torso of `body` and the last bone of one
/// of its legs, with the parts it follows and their weights.
fn webbed(body: &Body, hide: &Hide) -> Option<(usize, [u16; 4], [f32; 4])> {
    let ends = |l: &Leg| l.bones.last().map(|&b| u16::from(b));
    let last = |joint: u16| body.legs.iter().any(|l| ends(l) == Some(joint));
    let pairs = hide.joints.iter().zip(&hide.weights).enumerate();
    pairs
        .map(|(i, (joints, weights))| (i, *joints, *weights))
        .find(|(_, joints, weights)| {
            let on = |want: &dyn Fn(u16) -> bool| {
                (0..4).any(|slot| weights[slot] > 0.0 && want(joints[slot]))
            };
            on(&|j| j == 0) && on(&last)
        })
}

#[test]
fn no_hide_point_follows_both_a_last_leg_bone_and_the_torso() {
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
