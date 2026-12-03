//! Tests of the camera in a fight: a shake dies down and leaves the camera at rest, the setting
//! scales it to nothing, a heavy blow punches the view, and the lock picks the animal nearest the
//! middle of the view and turns toward it.

use bevy::prelude::*;

use super::feel::of_blow;
use super::lock::{flicked, pick, toward};
use super::shake::Shake;
use crate::combat::Weight;
use crate::render::CameraShake;
use crate::settings::Shake as Setting;
use crate::view::Look;

/// One frame at 60 per second.
const FRAME: f32 = 1.0 / 60.0;

/// Runs `shake` one frame over a camera that holds `held` and that the rig did not write since, as
/// `feel::lay` does, and returns what the camera holds after it.
fn frame(shake: &mut Shake, held: (Quat, f32), factor: f32) -> (Quat, f32) {
    shake.step(FRAME);
    let (rotation, fov) = shake.base(held.0, held.1);
    let (turn, widen) = (shake.turn(factor), shake.widen(factor));
    let laid = (rotation * turn, fov + widen);
    let calm = shake.trauma <= 0.0 && shake.punch_left <= 0.0;
    shake.lens = (!calm).then_some((laid.0, laid.1, turn, widen));
    laid
}

/// A crushing blow shakes and punches the camera, and within its seconds the camera is back where
/// the rig holds it and the shake asks for nothing more.
#[test]
fn the_camera_returns_to_rest() {
    let rig = (Quat::from_rotation_y(0.4), 1.2);
    let mut shake = Shake::default();
    let (asked, punch) = of_blow(&Weight::Crushing, true);
    shake.add(asked);
    shake.punch(punch.expect("a crushing blow punches"));
    let mut held = rig;
    let mut moved = false;
    for _ in 0..90 {
        held = frame(&mut shake, held, Setting::Full.factor());
        moved |= !held.0.abs_diff_eq(rig.0, 1e-4) || (held.1 - rig.1).abs() > 1e-4;
    }
    assert!(moved, "the blow never moved the camera");
    assert!(held.0.abs_diff_eq(rig.0, 1e-5), "{:?}", held.0);
    assert!((held.1 - rig.1).abs() < 1e-5, "fov {}", held.1);
    assert!(!shake.active());
}

/// With the setting Off a blow neither turns the camera nor changes the field of view; Low turns
/// it less than Full; a light blow does not punch.
#[test]
fn the_setting_scales_the_shake() {
    let mut shake = Shake::default();
    shake.add(CameraShake {
        amount: 1.0,
        seconds: 1.0,
    });
    shake.punch(0.07);
    shake.step(0.03);
    assert_eq!(shake.turn(Setting::Off.factor()), Quat::IDENTITY);
    assert_eq!(shake.widen(Setting::Off.factor()), 0.0);
    let low = shake
        .turn(Setting::Low.factor())
        .angle_between(Quat::IDENTITY);
    let full = shake
        .turn(Setting::Full.factor())
        .angle_between(Quat::IDENTITY);
    assert!(low < full && full < 0.08, "low {low}, full {full}");
    assert!(of_blow(&Weight::Light, true).1.is_none());
    assert_eq!(Setting::default(), Setting::Low);
}

/// Shakes add up to a trauma of 1 at most and die down by the end of the longest.
#[test]
fn shakes_add_and_die_down() {
    let mut shake = Shake::default();
    shake.add(CameraShake {
        amount: 0.8,
        seconds: 0.5,
    });
    shake.add(CameraShake {
        amount: 0.8,
        seconds: 0.2,
    });
    assert_eq!(shake.trauma, 1.0);
    for _ in 0..29 {
        shake.step(FRAME);
    }
    assert!(shake.trauma > 0.0);
    for _ in 0..3 {
        shake.step(FRAME);
    }
    assert_eq!(shake.trauma, 0.0);
}

/// The lock takes the animal nearest the middle of the view within reach, none behind, and turns
/// the view left toward one on its left.
#[test]
fn the_lock_picks_and_turns() {
    let [ahead, aside, behind, far] =
        [1, 2, 3, 4].map(|i| Entity::from_raw_u32(i).expect("an index"));
    let seen = [
        (aside, Vec3::new(4.0, 0.0, -6.0)),
        (ahead, Vec3::new(0.5, 0.0, -10.0)),
        (behind, Vec3::new(0.0, 0.0, 5.0)),
        (far, Vec3::new(0.0, 0.0, -80.0)),
    ];
    assert_eq!(pick(Vec3::ZERO, Vec3::NEG_Z, seen.into_iter()), Some(ahead));
    assert_eq!(
        pick(Vec3::ZERO, Vec3::NEG_Z, seen[2..].iter().copied()),
        None
    );
    let turn = toward(Quat::IDENTITY, Vec3::new(-1.0, 0.0, -1.0), 1.0);
    assert!(
        (turn.x - std::f32::consts::FRAC_PI_4).abs() < 1e-5 && turn.y.abs() < 1e-5,
        "{turn}"
    );
}

/// A flick breaks the lock by how fast the mouse turns, not by how far in one frame: a steady turn
/// of 3 radians a second keeps it at 30 and at 144 frames a second, one of 10 breaks it at both.
#[test]
fn a_flick_is_the_same_at_any_frame_rate() {
    for dt in [1.0 / 30.0, 1.0 / 144.0] {
        let turn = |speed: f32| Look {
            yaw_delta: speed * dt,
            ..Look::default()
        };
        assert!(!flicked(&turn(3.0), dt), "{dt}");
        assert!(flicked(&turn(10.0), dt), "{dt}");
    }
}
