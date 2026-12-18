//! Landing gear leg tests: extended gear stands vertical at full length, mid-fold swings smoothly
//! backward into the bay, and retracted gear stays compact.

use bevy::math::{DQuat, DVec3};
use bevy::prelude::*;

use super::{Leg, TUCK_ANGLE, fold, pose};
use crate::ship::body::Ship;
use crate::ship::gear::FOLDED;
use crate::space::Frame;
use crate::universe::BodyId;

/// Fully extended landing gear stands vertical at unit length with zero tilt.
#[test]
fn extended_gear_is_vertical_at_full_length() {
    let (length, rotation) = pose(1.0);
    assert_eq!(length, 1.0);
    assert_eq!(rotation, Quat::IDENTITY);
    assert!(rotation.angle_between(Quat::IDENTITY) < 1.0e-6);
    assert!((rotation * Vec3::NEG_Y - Vec3::NEG_Y).length() < 1.0e-6);
}

/// Mid-fold gear interpolates smoothly between compact and vertical with a backward pitch tuck,
/// easing gently near both endpoints.
#[test]
fn mid_fold_tucks_smoothly_backward() {
    let (mid_len, mid_rot) = pose(0.5);
    assert!(mid_len > FOLDED as f32 && mid_len < 1.0);
    let mid_tilt = mid_rot.angle_between(Quat::IDENTITY);
    assert!((mid_tilt - TUCK_ANGLE * 0.5).abs() < 1.0e-5, "{mid_tilt}");
    let foot_dir = mid_rot * Vec3::NEG_Y;
    assert!(foot_dir.z > 0.1 && foot_dir.y < 0.0, "{foot_dir}");
    let samples: Vec<(f32, f32)> = (0..=40)
        .map(|i| {
            let (len, rot) = pose(f64::from(i) / 40.0);
            (len, rot.angle_between(Quat::IDENTITY))
        })
        .collect();
    assert!(samples.windows(2).all(|w| w[1].0 >= w[0].0));
    assert!(samples.windows(2).all(|w| w[1].1 <= w[0].1));
    let start_step = samples[1].0 - samples[0].0;
    let mid_step = samples[21].0 - samples[20].0;
    assert!(start_step < mid_step * 0.25, "{start_step} {mid_step}");
}

/// Retracted gear stays compact at folded scale and swings to full tuck angle, while `fold` only
/// moves the legs belonging to the local ship.
#[test]
fn retracted_gear_stays_compact_and_only_moves_own_legs() {
    let (length, rotation) = pose(0.0);
    assert!((length - FOLDED as f32).abs() < 1.0e-6);
    assert!((rotation.angle_between(Quat::IDENTITY) - TUCK_ANGLE).abs() < 1.0e-5);
    let mut app = App::new();
    app.add_systems(Update, fold);
    let ship = Ship {
        gear: 0.0,
        ..Ship::at_rest(
            Frame::Surface(BodyId::default()),
            DVec3::ZERO,
            DQuat::IDENTITY,
        )
    };
    let hull = app.world_mut().spawn(ship).id();
    let other = app.world_mut().spawn_empty().id();
    let own_leg = app
        .world_mut()
        .spawn((Leg, Transform::default(), ChildOf(hull)))
        .id();
    let other_leg = app
        .world_mut()
        .spawn((Leg, Transform::default(), ChildOf(other)))
        .id();
    app.update();
    let own = *app.world().get::<Transform>(own_leg).expect("own leg");
    let foreign = *app.world().get::<Transform>(other_leg).expect("other leg");
    assert!((own.scale.y - FOLDED as f32).abs() < 1.0e-6);
    assert!((own.rotation.angle_between(Quat::IDENTITY) - TUCK_ANGLE).abs() < 1.0e-5);
    assert_eq!(foreign, Transform::default());
}
