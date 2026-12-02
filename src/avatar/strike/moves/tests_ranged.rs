//! Tests of the ranged poses: every hand stays in the reach of its arm, the aim raises the weapon,
//! a reload ends where it began, and a shot kicks the hands back.

use bevy::prelude::*;

use super::super::super::tune::{FOREARM, SHOULDER, UPPER_ARM};
use super::super::tune::HAND_GRIP;
use super::Family;
use super::ranged::{Hold, Ranged, hands, layer};
use crate::craft::gun::GunKind;

/// Every hold.
const HOLDS: [Hold; 4] = [Hold::One, Hold::Two, Hold::Shoulder, Hold::Bow];

/// Returns the shoulder of `side`, 0 left and 1 right, in the frame of the torso.
fn shoulder(side: usize) -> Vec3 {
    Vec3::new(SHOULDER[0] * [-1.0, 1.0][side], SHOULDER[1], SHOULDER[2])
}

/// At the hip, at the aim, through a reload, with a kick and looking up or down, no hand is further
/// from its shoulder than the arm and the grip reach.
#[test]
fn every_hand_is_in_reach() {
    let arm = UPPER_ARM + FOREARM + HAND_GRIP;
    for hold in HOLDS {
        for (aim, reload, recoil, pitch) in [
            (0.0, 0.0, 0.0, 0.0),
            (1.0, 0.0, 1.0, 0.6),
            (0.5, 0.5, 0.0, -0.6),
            (0.0, 0.25, 0.5, 0.3),
        ] {
            let ranged = Ranged {
                aim,
                reload,
                recoil,
                pitch,
            };
            for (side, hand) in hands(hold, &ranged).into_iter().rev().enumerate() {
                let far = hand.distance(shoulder(side));
                assert!(far <= arm + 1e-3, "{hold:?} {ranged:?} side {side}: {far}");
            }
        }
    }
}

/// The aim raises the hand on the trigger or the string above where it is held at the hip.
#[test]
fn the_aim_raises_the_weapon() {
    for hold in HOLDS {
        let hip = hands(hold, &Ranged::default())[0];
        let aim = Ranged {
            aim: 1.0,
            ..default()
        };
        assert!(hands(hold, &aim)[0].y > hip.y + 0.1, "{hold:?}");
    }
}

/// A reload lowers the weapon and sends the free hand to the belt, and ends where it began.
#[test]
fn a_reload_ends_where_it_began() {
    let rest = hands(Hold::Two, &Ranged::default());
    let at = |reload: f32| {
        hands(
            Hold::Two,
            &Ranged {
                reload,
                ..default()
            },
        )
    };
    let middle = at(0.5);
    assert!(middle[1].distance(rest[1]) > 0.2 && middle[0].y < rest[0].y + 1e-3);
    let end = at(0.999);
    assert!(end[0].distance(rest[0]) < 0.01 && end[1].distance(rest[1]) < 0.01);
}

/// A shot pushes both hands back toward the body, and the chest leans back with it.
#[test]
fn a_shot_kicks_back() {
    let kicked = Ranged {
        recoil: 1.0,
        ..default()
    };
    let (rest, back) = (
        hands(Hold::One, &Ranged::default()),
        hands(Hold::One, &kicked),
    );
    assert!(back[0].z > rest[0].z + 0.03);
    let pistol = Family::of_gun(GunKind::FlintlockPistol);
    assert_eq!(pistol, Family::Sidearm);
    let held = layer(pistol, &kicked, 0.5);
    assert!(held.trunk[1] < 0.0 && held.weight == 0.5 && held.arms.iter().all(Option::is_some));
    assert_eq!(Family::of_gun(GunKind::MineralRifle).hold(), Hold::Two);
}
