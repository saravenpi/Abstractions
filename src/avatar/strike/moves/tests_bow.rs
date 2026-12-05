//! Tests of the bow: drawn and loosed from the hip to the aim no hand leaves the reach of its arm,
//! the chest turns side-on at the aim while the arrow stays on the look, the draw pulls the string
//! hand back to the anchor, and a loosed string snaps it back and out.

use bevy::prelude::*;

use super::super::super::tune::{FOREARM, UPPER_ARM};
use super::super::tune::HAND_GRIP;
use super::Family;
use super::ranged::{Hold, Ranged, hands, layer};
use super::tests_ranged::shoulder;
use super::tune::LOOSE;

/// How far the arrow may point off the look at the aim, in degrees.
const ON_LOOK: f32 = 2.0;

/// Returns stance `i` of 660: the aim in quarters, the draw in tenths, no kick, a fading one, a
/// just-loosed one and a full one, looking down, level and up.
fn stance(i: usize) -> Ranged {
    Ranged {
        aim: (i % 5) as f32 / 4.0,
        draw: (i / 5 % 11) as f32 / 10.0,
        recoil: [0.0, 0.02, LOOSE, 1.0][i / 55 % 4],
        pitch: [-0.6, 0.0, 0.6][i / 220],
        ..default()
    }
}

/// Returns the right then the left hand of the bow at the full aim drawn `draw` with the kick
/// `recoil`, in the frame of the look: the side-on turn of the chest taken back out.
fn looked(draw: f32, recoil: f32) -> [Vec3; 2] {
    let ranged = Ranged {
        aim: 1.0,
        draw,
        recoil,
        ..default()
    };
    let chest = Quat::from_rotation_y(layer(Family::Bow, &ranged, 1.0).trunk[0]);
    hands(Hold::Bow, &ranged).map(|hand| chest * hand)
}

/// From the hip to the aim, through the whole draw and the snap of the release, looking up or
/// down, no hand on the bow is further from its shoulder than the arm and the grip reach.
#[test]
fn the_bow_stays_in_reach_through_the_draw_and_the_snap() {
    let arm = UPPER_ARM + FOREARM + HAND_GRIP;
    for ranged in (0..660).map(stance) {
        for (side, hand) in hands(Hold::Bow, &ranged).into_iter().rev().enumerate() {
            let far = hand.distance(shoulder(side));
            assert!(far <= arm + 1e-3, "{ranged:?} side {side}: {far}");
        }
    }
}

/// At the aim the chest turns right, side-on to the target, while the arrow from the string hand to
/// the bow hand lies along the look at every draw; at the hip the chest stays square.
#[test]
fn the_bow_draws_side_on_along_the_look() {
    let aimed = Ranged {
        aim: 1.0,
        ..default()
    };
    assert!(layer(Family::Bow, &aimed, 1.0).trunk[0] < -0.4);
    assert!(layer(Family::Bow, &Ranged::default(), 1.0).trunk[0].abs() < 1e-6);
    for draw in [0.0, 0.5, 1.0] {
        let [right, left] = looked(draw, 0.0);
        let off = (left - right).angle_between(Vec3::NEG_Z).to_degrees();
        assert!(
            off < ON_LOOK,
            "drawn {draw}: the arrow is {off} degrees off the look"
        );
    }
}

/// The draw pulls the string hand from near the bow back to the anchor under the cheek, and pushes
/// the bow out.
#[test]
fn the_draw_pulls_the_string_hand_back() {
    let ([rest, bow], [full, pushed]) = (looked(0.0, 0.0), looked(1.0, 0.0));
    assert!(full.z > rest.z + 0.15, "rest {rest} full {full}");
    assert!(pushed.z < bow.z - 0.1, "bow {bow} pushed {pushed}");
    assert!(full.y > 0.35, "the anchor is at the cheek: {full}");
}

/// A loosed string snaps the string hand back and out past the anchor, the bow hand stays where it
/// was, and the hand settles back on the string as the kick fades.
#[test]
fn a_loosed_string_snaps_the_hand_back_and_out() {
    let [anchor, _] = looked(1.0, 0.0);
    let [rest, bow] = looked(0.0, 0.0);
    let [snapped, held] = looked(0.0, LOOSE);
    assert!(
        snapped.z > anchor.z + 0.05 && snapped.x > anchor.x + 0.05,
        "snapped {snapped}"
    );
    assert!(held.distance(bow) < 1e-4, "the bow hand moves to {held}");
    let settled = looked(0.0, LOOSE * 0.05)[0];
    assert!(settled.distance(rest) < 0.01, "settled at {settled}");
}
