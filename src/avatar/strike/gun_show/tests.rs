//! Tests of the held gun: for every kind, at the hip and at the aim, the muzzle is ahead of the
//! grip along the look, the stock behind it, the off hand on the fore end, and the rounds leave from
//! the front of the barrel toward the point the crosshair aims at, in third and in first person.

use bevy::prelude::*;

use super::super::moves::Family;
use super::super::moves::ranged::{Hold, Ranged};
use super::super::tune::HAND_GRIP;
use super::hold::{dip, first_person_offset, mouth};
use super::stage::{gap, on_targets, past_muzzle, placed, posed, stances};
use crate::craft::gun::sight::{aimed, target};
use crate::craft::gun::{GunKind, KINDS};

/// How far ahead of or behind the hand a part must lie to count, in metres.
const CLEAR: f32 = 0.04;

/// How far the muzzle may sit behind the front of the barrel, in metres.
const FRONT: f32 = 0.03;

/// How close a round must pass to the point the crosshair aims at, in metres.
const AIMED: f32 = 0.02;

/// How far the barrel may point off the look at the aim, in degrees.
const AIM_CANT: f32 = 3.0;

/// How far the barrel may point off the look at the hip, in degrees.
const HIP_CANT: f32 = 8.0;

/// How far a hand on a long gun may miss its target, in metres.
const REACHED: f32 = 0.03;

/// Every gun but the bow, held in its hand targets, points its barrel along the look, within
/// [`AIM_CANT`] at the aim and [`HIP_CANT`] at the hip, its muzzle ahead of the grip and its stock
/// behind the hand, looking down, level and up.
#[test]
fn every_gun_points_ahead_with_its_stock_behind_the_hand() {
    for kind in KINDS.into_iter().filter(|kind| *kind != GunKind::Bow) {
        for ranged in stances() {
            let (gun, [right, _]) = on_targets(kind, &ranged);
            let look = Quat::from_rotation_x(ranged.pitch) * Vec3::NEG_Z;
            let off = (gun.rotation * Vec3::NEG_Z)
                .angle_between(look)
                .to_degrees();
            let most = if ranged.aim > 0.5 { AIM_CANT } else { HIP_CANT };
            assert!(
                off < most,
                "{kind:?} {ranged:?}: barrel {off} degrees off the look"
            );
            let ahead = (mouth(gun, kind) - right).dot(look);
            let tris = placed(kind, gun);
            let along = tris
                .iter()
                .flat_map(|tri| tri.v)
                .map(|v| (v - right).dot(look));
            let back = along.fold(f32::MAX, f32::min);
            assert!(ahead > CLEAR, "{kind:?} {ranged:?}: muzzle {ahead}");
            assert!(back < -CLEAR, "{kind:?} {ranged:?}: stock {back}");
        }
    }
}

/// The target of the off hand lies on the gun: on the fore end, between the grip and the muzzle,
/// for a long gun at the hip and at the aim, and on the grip hand of a sidearm at the aim.
#[test]
fn the_off_hand_holds_the_fore_end() {
    for kind in KINDS {
        let hold = Family::of_gun(kind).hold();
        let long = matches!(hold, Hold::Two | Hold::Shoulder);
        for ranged in stances().filter(|r| long || (hold == Hold::One && r.aim > 0.5)) {
            let (gun, [right, left]) = on_targets(kind, &ranged);
            let reach = gap(left, &placed(kind, gun));
            assert!(reach < HAND_GRIP, "{kind:?} {ranged:?}: off hand {reach}");
            if long {
                let barrel = gun.rotation * Vec3::NEG_Z;
                let along = (left - right).dot(barrel);
                let muzzle = (mouth(gun, kind) - right).dot(barrel);
                assert!(along > CLEAR, "{kind:?} {ranged:?}: off hand {along}");
                assert!(along < muzzle, "{kind:?} {ranged:?}: off hand {along}");
            }
        }
    }
}

/// The rounds of every gun leave from the front of its barrel, held in the hands in third person
/// and before the eye in first person, from the hip to the full aim.
#[test]
fn the_rounds_leave_the_front_of_the_barrel() {
    for kind in KINDS.into_iter().filter(|kind| *kind != GunKind::Bow) {
        for ranged in stances() {
            let past = past_muzzle(kind, on_targets(kind, &ranged).0);
            assert!(past < FRONT, "{kind:?} {ranged:?}: {past}");
        }
    }
    for kind in KINDS {
        for ads in [0.0, 1.0] {
            let gun = first_person_offset(kind, ads, 0.0, 0.0);
            let past = past_muzzle(kind, gun);
            assert!(past < FRONT, "{kind:?} first person {ads}: {past}");
            assert!(mouth(gun, kind).z < -0.3, "{kind:?} first person {ads}");
        }
    }
}

/// A body whose arms reach for the aim holds every gun with its muzzle ahead of the grip hand and
/// its stock behind it, and the bow in its left hand ahead of the right hand on the string.
#[test]
fn the_posed_arms_hold_every_gun_ahead_at_the_aim() {
    let ranged = Ranged {
        aim: 1.0,
        ..default()
    };
    for kind in KINDS {
        let (gun, [right, left], _) = posed(kind, &ranged);
        let grip = [right, left][usize::from(kind == GunKind::Bow)];
        let muzzle = mouth(gun, kind);
        let tris = placed(kind, gun);
        let back = tris
            .iter()
            .flat_map(|tri| tri.v)
            .map(|v| v.z)
            .fold(f32::MIN, f32::max);
        assert!(muzzle.z < grip.z, "{kind:?}: muzzle {muzzle} grip {grip}");
        assert!(
            muzzle.z < right.z - CLEAR,
            "{kind:?}: muzzle {muzzle} right {right}"
        );
        assert!(back > grip.z, "{kind:?}: back {back} grip {grip}");
    }
}

/// A round of every gun, from its muzzle in the hands in third person or before the eye in first
/// person at the hip and at the aim, flies through the point the crosshair aims at 5 m and 50 m
/// away.
#[test]
fn every_round_flies_to_the_aimed_point() {
    let eye = Transform::from_xyz(0.0, 0.55, 0.0);
    let behind =
        Transform::from_xyz(0.45, 0.85, 2.6).looking_to(Vec3::new(0.0, -0.08, -1.0), Vec3::Y);
    let ranged = Ranged {
        aim: 1.0,
        ..default()
    };
    for kind in KINDS {
        let third = (behind, posed(kind, &ranged).0);
        let first = [0.0, 1.0].map(|ads| (eye, eye * first_person_offset(kind, ads, 0.0, 0.0)));
        for (camera, gun) in [third, first[0], first[1]] {
            let view = (camera.translation, camera.forward().as_vec3());
            let muzzle = mouth(gun, kind);
            for far in [5.0, 50.0] {
                let point = aimed(view, |from, to| Some(from + (to - from).normalize() * far));
                let miss = (point - muzzle)
                    .reject_from(target(muzzle, point, view) - muzzle)
                    .length();
                assert!(miss < AIMED, "{kind:?} {camera:?} at {far} m: {miss}");
                assert!(point.distance(view.0) > far - 1e-3, "{kind:?} at {far} m");
            }
        }
    }
}

/// Both arms reach the hands of every long gun, at the hip and at the aim, looking down, level and
/// up: no hand floats off the grip or the fore end.
#[test]
fn both_hands_reach_a_long_gun() {
    let long = |kind: &GunKind| matches!(Family::of_gun(*kind).hold(), Hold::Two | Hold::Shoulder);
    for kind in KINDS.into_iter().filter(long) {
        for ranged in stances() {
            let (_, palms, targets) = posed(kind, &ranged);
            for (palm, target) in palms.into_iter().zip(targets) {
                let miss = palm.distance(target);
                assert!(
                    miss < REACHED,
                    "{kind:?} {ranged:?}: hand {miss} off {target}"
                );
            }
        }
    }
}

/// As a load seats, a gun in first person is shoved past its full dip, and a bow, which seats no
/// load, is not.
#[test]
fn only_a_gun_that_seats_a_load_is_shoved() {
    let at = |kind: GunKind| dip(kind, kind.stats().reload * (1.0 - 0.765));
    assert!(
        at(GunKind::FlintlockPistol) > 1.1,
        "the pistol was not shoved"
    );
    assert!(at(GunKind::Bow) <= 1.0, "the bow was shoved");
}
