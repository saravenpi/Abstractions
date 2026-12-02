//! The flight gear inside the controller: touchdown, keys and the velocity it hands back.

use bevy::prelude::*;

use crate::gear::FlightState;
use crate::gear::tune::REF_GRAVITY;
use crate::gear::{Gear, Mode};
use crate::player::controller::Motion;
use crate::player::flight::*;
use crate::player::ground::Ground;
use crate::player::intent::Intent;

/// Returns a gear in `mode` moving at `velocity`.
fn gear(mode: Mode, velocity: Vec3) -> Gear {
    Gear {
        state: FlightState {
            mode,
            velocity,
            ..FlightState::default()
        },
        ..Gear::default()
    }
}

/// A flying body lands only on contact, a sliding one stays on the ground within the snap,
/// and a slide follows the slope while a glide keeps its own velocity.
#[test]
fn the_gear_touches_down_on_contact_and_slides_along_the_ground() {
    let near = Ground {
        normal: Vec3::new(0.0, 0.8, 0.6),
        gap: 0.3,
        under: None,
    };
    let on = Ground { gap: 0.02, ..near };
    assert!(!touching(Mode::Fly, Some(near), 0) && touching(Mode::Fly, Some(on), 0));
    assert!(touching(Mode::Slide, Some(near), 0) && touching(Mode::Off, Some(near), 0));
    assert!(!touching(Mode::Off, None, 0));
    let fast = Vec3::new(0.0, -2.0, -12.0);
    assert_eq!(carried(&gear(Mode::Off, fast), Some(on), 0.016), None);
    assert_eq!(
        carried(&gear(Mode::Glide, fast), Some(on), 0.016),
        Some(fast)
    );
    let slid = carried(&gear(Mode::Slide, fast), Some(on), 0.016).unwrap();
    assert!(slid.dot(on.normal).abs() < 1e-4 && (slid.length() - 12.0).abs() < 1e-3);
    let mut sliding = gear(Mode::Slide, fast);
    assert_eq!(settle(&mut sliding, Vec3::new(1.0, -3.0, -9.0)).y, 0.0);
}

/// Returns the air of the key tests: a wind along +X, the view dead ahead.
fn air() -> Air {
    Air {
        density: 1.2,
        wind: Vec3::X,
        clearance: 9.0,
        look: Vec3::NEG_Z,
        aim: Vec2::ZERO,
        gravity: REF_GRAVITY,
        liquid: 1000.0,
    }
}

/// Returns the intent of the key tests: forward, left, the sprint and half a right yaw held.
fn held() -> Intent {
    Intent {
        wish: Vec3::ZERO,
        forward: 1.0,
        right: -1.0,
        sprint: true,
        crouch: false,
        jump: false,
        yaw: 0.5,
        steer: false,
    }
}

/// Fired boots reach the gear, the sprint key alone never, the wingsuit asked open or not: the
/// boots are fired by a press in the air, see `asks::ask`. The forward key pushes the nose down
/// and the yaw keys turn.
#[test]
fn keys_map_to_the_gear() {
    let (air, mut intent) = (air(), held());
    let mut motion = Motion::default();
    let told = input(&motion, &intent, &air, (false, false));
    assert!(!told.boost && !told.deploy);
    assert_eq!((told.pitch, told.roll, told.wind), (-1.0, -1.0, Vec3::X));
    assert_eq!(told.yaw, 0.5);
    motion.wings = true;
    assert!(!input(&motion, &intent, &air, (false, false)).boost);
    (motion.wings, intent.sprint, motion.boots) = (false, false, true);
    let told = input(&motion, &intent, &air, (true, true));
    assert!(told.boost && told.grounded && told.in_water);
}

/// Folded the view aims the body, but a body that moves away from the view heads where it goes,
/// so its wings never open against its way; on the wings only while the steer button is held.
#[test]
fn the_view_aims_the_wings_only_while_it_steers() {
    let (air, mut intent) = (air(), held());
    let mut motion = Motion::default();
    assert_eq!(
        input(&motion, &intent, &air, (false, false)).aim,
        Some(Vec2::ZERO)
    );
    motion.velocity = Vec3::new(8.0, -1.0, -1.0);
    let aside = input(&motion, &intent, &air, (false, false)).aim;
    assert_eq!(
        aside,
        Some(Vec2::ZERO),
        "a quarter turn off the view is the view"
    );
    motion.velocity = Vec3::new(0.0, -1.0, 8.0);
    let headed = input(&motion, &intent, &air, (false, false)).aim;
    assert!(headed.is_some_and(|aim| (aim.x.abs() - std::f32::consts::PI).abs() < 1e-5));
    motion.velocity = Vec3::ZERO;
    motion.wings = true;
    assert_eq!(input(&motion, &intent, &air, (false, false)).aim, None);
    intent.steer = true;
    assert_eq!(
        input(&motion, &intent, &air, (false, false)).aim,
        Some(Vec2::ZERO)
    );
}
