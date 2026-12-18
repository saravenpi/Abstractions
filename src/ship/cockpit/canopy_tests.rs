//! Canopy animation tests: the hinge tracks linear angle bounds while applying smoothstep
//! hydraulic easing to the rendered transform rotation.

use std::time::Duration;

use bevy::prelude::*;
use bevy::time::TimeUpdateStrategy;

use super::{Canopy, eased_angle, swing, swung};
use crate::ship::cockpit::state::Cockpit;
use crate::ship::cockpit::tune::CANOPY_OPEN;

/// The eased canopy angle matches the closed and open stops exactly, accelerates gently from the
/// latch, and cushions smoothly as it approaches the open stop.
#[test]
fn the_canopy_curve_eases_at_both_stops() {
    assert_eq!(eased_angle(0.0), 0.0);
    assert_eq!(eased_angle(CANOPY_OPEN.0), CANOPY_OPEN.0);
    assert_eq!(eased_angle(-1.0), 0.0);
    assert_eq!(eased_angle(CANOPY_OPEN.0 * 2.0), CANOPY_OPEN.0);
    let quarter = eased_angle(CANOPY_OPEN.0 * 0.25);
    let half = eased_angle(CANOPY_OPEN.0 * 0.5);
    let three_quarters = eased_angle(CANOPY_OPEN.0 * 0.75);
    assert!(quarter < CANOPY_OPEN.0 * 0.25, "{quarter}");
    assert!((half - CANOPY_OPEN.0 * 0.5).abs() < 1.0e-6, "{half}");
    assert!(three_quarters > CANOPY_OPEN.0 * 0.75, "{three_quarters}");
    assert!((quarter + three_quarters - CANOPY_OPEN.0).abs() < 1.0e-6);
}

/// The `swung` step moves monotonically toward open or shut within `CANOPY_OPEN.1 * dt` and stops
/// cleanly at the endpoints, while `swing` rotates the hinge transform along X by the eased curve.
#[test]
fn the_canopy_swings_and_cushions_in_the_world() {
    let mut now = 0.0;
    for _ in 0..40 {
        now = swung(now, true, 0.1);
    }
    assert_eq!(now, CANOPY_OPEN.0);
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
            250,
        )))
        .add_systems(Update, swing);
    let ship = app
        .world_mut()
        .spawn(Cockpit {
            open: true,
            ..default()
        })
        .id();
    let hinge = app
        .world_mut()
        .spawn((Canopy::default(), Transform::default(), ChildOf(ship)))
        .id();
    app.update();
    app.update();
    let canopy = *app.world().get::<Canopy>(hinge).expect("canopy");
    let transform = *app.world().get::<Transform>(hinge).expect("transform");
    let expected = Quat::from_rotation_x(eased_angle(canopy.angle));
    assert!(canopy.angle > 0.0 && canopy.angle < CANOPY_OPEN.0);
    assert!(transform.rotation.angle_between(expected) < 1.0e-5);
    assert!(transform.rotation.angle_between(Quat::IDENTITY) < canopy.angle);
}
