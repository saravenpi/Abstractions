//! Tests of hits: the sweep meets the hurtbox of a part, the sweet spot, the blow and the
//! kickback, and the one hit-stop a blow follows.

use bevy::prelude::*;

use super::hit::{Bounds, radius, sweet, touch};
use super::recoil::{gain, steady};
use super::sense::landed;
use super::stage::{blade, club};
use super::stop::Hitstop;
use super::tune::{KICK, STOP_WAIT, SWEET_FLOOR};
use crate::combat::{HitStop, Stroke};

/// A unit box at the origin.
const BOX: Bounds = Bounds {
    centre: Vec3::ZERO,
    half: Vec3::splat(0.5),
};

/// A blade swept through the hurtbox of a part meets it at its skin; one that passes a centimetre
/// clear of the skin misses, and one a centimetre inside it meets it.
#[test]
fn the_sweep_meets_the_skin_and_misses_beside_it() {
    let part = GlobalTransform::IDENTITY;
    let pad = 0.02;
    let across = |y: f32| {
        let was = [Vec3::new(-2.0, y, 0.0), Vec3::new(-2.0, y, 1.0)];
        let now = [Vec3::new(2.0, y, 0.0), Vec3::new(2.0, y, 1.0)];
        touch(&Stroke::line(was, now), &part, &BOX, pad)
    };
    let met = across(0.0).expect("goes through");
    assert!((met.at.length() - 0.5).abs() < 1e-3, "{:?}", met.at);
    assert!(across(0.5 + pad + 0.01).is_none());
    assert!(across(0.5 + pad - 0.01).is_some());
}

/// The sweep is tested against the hurtbox of a moved, turned and stretched part.
#[test]
fn the_sweep_meets_a_placed_part() {
    let part = GlobalTransform::from(
        Transform::from_xyz(5.0, 1.0, 0.0)
            .with_rotation(Quat::from_rotation_y(0.7))
            .with_scale(Vec3::new(0.4, 1.0, 2.0)),
    );
    let grip = Vec3::new(5.0, 1.0, 3.0);
    let was = [grip, Vec3::new(4.0, 1.0, 2.0)];
    let now = [grip, Vec3::new(6.0, 1.0, 2.0)];
    assert!(touch(&Stroke::line(was, now), &part, &BOX, 0.0).is_none());
    let deep = [grip, Vec3::new(5.0, 1.0, 0.0)];
    let met = touch(&Stroke::line(was, deep), &part, &BOX, 0.0).expect("the head reaches into it");
    assert!(met.at.distance(Vec3::new(5.0, 1.0, 0.0)) < 1.5);
}

/// The head is the sweet spot: all the energy there, less towards the grip, never under the floor.
#[test]
fn the_head_is_the_sweet_spot() {
    assert_eq!(sweet(0.6, 0.6), 1.0);
    assert!(sweet(0.4, 0.6) < 1.0 && sweet(0.4, 0.6) > sweet(0.2, 0.6));
    assert_eq!(sweet(0.0, 0.6), SWEET_FLOOR);
    let r = radius(
        Vec3::ZERO,
        Vec3::new(0.0, 1.0, 0.0),
        Vec3::new(0.3, 0.4, 0.0),
    );
    assert!((r - 0.4).abs() < 1e-6);
}

/// A blow at the head carries the swing energy; one near the grip less; the kickback stun is at
/// most 0.1 s and shorter when the blow gives more of its energy away.
#[test]
fn a_blow_carries_the_swing() {
    let held = club();
    let tip = Vec3::Y * held.build.reach();
    let (head, stun) = landed(&held, [Vec3::ZERO, tip], Vec3::Y * held.build.shaft.length);
    assert!((head.energy - held.swing.energy).abs() / held.swing.energy < 1e-4);
    let (near, _) = landed(&held, [Vec3::ZERO, tip], Vec3::Y * 0.05);
    assert!(near.energy < head.energy);
    assert!((0.0..=KICK).contains(&stun));
    let (_, light) = landed(&blade(), [Vec3::ZERO, tip], tip);
    assert!((0.0..=KICK).contains(&light));
}

/// The hitstop of a blow keeps no clock of its own: it follows the one pause of the fight and ends
/// with it, and lets go of an animal whose pause never started.
#[test]
fn one_hit_stop_per_hit() {
    let mut stop = Hitstop::default();
    let mut pause = HitStop { left: 0.1 };
    assert!(!stop.follow(&pause));
    assert_eq!((stop.left, stop.total), (0.1, 0.1));
    pause.left = 0.05;
    assert!(!stop.follow(&pause));
    assert_eq!((stop.left, stop.total), (0.05, 0.1));
    pause.left = 0.0;
    assert!(stop.follow(&pause));
    let (mut lone, none) = (Hitstop::default(), HitStop::default());
    assert!(!lone.follow(&none));
    assert!((0..STOP_WAIT).any(|_| lone.follow(&none)));
}

/// A blow kicks the camera along its direction, by more for more energy, and the kick is gone when
/// the hitstop ends.
#[test]
fn the_camera_is_kicked_along_the_blow() {
    assert!((gain(0.0) - 0.5).abs() < 1e-5 && (gain(1.0e4) - 2.0).abs() < 1e-5);
    assert!(gain(0.0) < gain(100.0) && gain(100.0) < gain(1.0e4));
    let mut stop = Hitstop::default();
    (stop.left, stop.total, stop.camera) = (0.1, 0.1, 1.0);
    (stop.along, stop.gain) = (Vec3::X, 1.0);
    let mut camera = Transform::IDENTITY;
    steady(&mut camera, &GlobalTransform::IDENTITY, &mut stop, 0.0);
    assert!(camera.translation.x > 0.0 && camera.translation.y.abs() < 1e-6);
    stop.left = 0.0;
    steady(&mut camera, &GlobalTransform::IDENTITY, &mut stop, 0.0);
    assert!(camera.translation.length() < 1e-6);
}
