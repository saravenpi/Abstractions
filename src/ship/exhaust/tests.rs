//! Exhaust tests: the shape of a plume follows the thrust and the air, the engines spool over
//! their time, and the state of a ship comes from its real thrust.

use bevy::math::{DQuat, DVec3};
use bevy::prelude::*;

use super::drive::{plume_rotation, shimmer};
use super::jets::{Kind, jets};
use super::shape::{Shape, ease, shape, spool, warp};
use super::state::{Exhaust, demand, lift};
use super::tune::{CARRY, GIMBAL_MAX, SCROLL, SPOOL_DOWN, SPOOL_UP};
use crate::ship::body::Ship;
use crate::ship::flight::{BOOST, Report};
use crate::ship::tune::LIFT_ACCEL;
use crate::space::Frame;
use crate::universe::BodyId;

/// Thick air holds the gas in a narrow, bright jet with shock diamonds; vacuum lets it spread into
/// a wider, long, faint plume with none, whose envelope fades as it widens. Since 0.11.0 the
/// vacuum plume is 1.8 times as wide as in thick air, down from 2.8: the owner found it far too
/// wide.
#[test]
fn thin_air_widens_and_dims_the_plume() {
    let (thick, vacuum) = (shape(0.3, 1.0, 1.0), shape(0.3, 1.0, 0.0));
    assert!(vacuum.width > 1.5 * thick.width, "{vacuum:?} {thick:?}");
    assert!(vacuum.width < 2.0 * thick.width, "{vacuum:?} {thick:?}");
    assert!((vacuum.spread * thick.width - vacuum.width).abs() < 1.0e-6);
    assert_eq!(thick.spread, 1.0);
    assert!(vacuum.length > 2.0 * thick.length);
    assert!(vacuum.bright < 0.5 * thick.bright);
    assert!(thick.shock > 0.99 && vacuum.shock == 0.0);
}

/// More thrust gives a longer, wider, brighter plume, and none gives nothing.
#[test]
fn the_plume_follows_the_thrust() {
    let (half, full) = (shape(0.3, 0.5, 1.0), shape(0.3, 1.0, 1.0));
    assert!(full.length > half.length && full.width > half.width && full.bright > half.bright);
    assert_eq!(shape(0.3, 0.0, 1.0), Shape::default());
    assert_eq!(warp(0.3, 0.0), Shape::default());
}

/// The noise scrolls at the speed of the exhaust, capped where the eye still sees it flow.
#[test]
fn the_noise_scroll_is_capped() {
    for air in [0.0, 0.5, 1.0] {
        assert!(shape(0.3, 1.0, air).scroll <= SCROLL);
    }
    assert!(shape(0.3, 1.0, 1.0).scroll > 0.0);
}

/// The warp plume is longer and narrower than the longest thrust plume, whatever the air.
#[test]
fn the_warp_plume_is_a_long_narrow_streak() {
    let (streak, thrust) = (warp(0.3, 1.0), shape(0.3, 1.0, 0.0));
    assert!(streak.length > thrust.length && streak.width < thrust.width);
    assert!(warp(0.3, 0.5).length < streak.length);
}

/// An engine spools up to 63 percent of what is asked in its spool-up time and shuts down to 37
/// percent in its shut-down time, and cools more slowly than it spools.
#[test]
fn the_engines_spool_over_their_time() {
    let up = spool(0.0, 1.0, SPOOL_UP);
    let down = spool(1.0, 0.0, SPOOL_DOWN);
    assert!((up - 0.632).abs() < 0.01, "{up}");
    assert!((down - 0.368).abs() < 0.01, "{down}");
    let (mut warm, mut cool) = (0.0, 1.0);
    for _ in 0..60 {
        warm = ease(warm, 1.0, (0.8, 5.0), 1.0 / 60.0);
        cool = ease(cool, 0.0, (0.8, 5.0), 1.0 / 60.0);
    }
    assert!(warm > 0.7 && cool > 0.8, "{warm} {cool}");
}

/// The lift nozzles carry the push of the vertical thrusters, as a share of their full push, the
/// lever on the gear, and are shut at rest and in fast forward flight. Before 0.11.0 they shut
/// over a dynamic pressure of 400 Pa, so in thin air and in space a pitch fired them.
#[test]
fn the_lift_nozzles_follow_the_vertical_push() {
    let ship = Ship::at_rest(
        Frame::Surface(BodyId::default()),
        DVec3::Y * 6.0e6,
        DQuat::IDENTITY,
    );
    let still = (0.0, DVec3::ZERO);
    let report = Report {
        proper: DVec3::Y * LIFT_ACCEL * 0.4,
        ..Report::default()
    };
    assert!((lift(&ship, &report, still) - 0.4).abs() < 1.0e-5);
    let landed = Ship {
        landed: true,
        ..ship.clone()
    };
    assert_eq!(lift(&landed, &report, (1.0, DVec3::ZERO)), 0.0);
    let fast = (1.0, ship.forward() * CARRY.1 * 2.0);
    assert_eq!(lift(&ship, &report, fast), 0.0);
    let turned = Ship {
        rot: DQuat::from_rotation_x(std::f64::consts::PI),
        ..ship.clone()
    };
    assert_eq!(lift(&turned, &report, still), 0.0);
    let gear = Ship {
        touching: true,
        ..ship
    };
    assert_eq!(lift(&gear, &report, still), 0.0);
    assert!((lift(&gear, &report, (0.6, DVec3::ZERO)) - 0.6).abs() < 1.0e-6);
}

/// The attitude jets follow the stick without the assist, and with it the gap between the turn
/// the stick asks for and the turn the ship has.
#[test]
fn the_attitude_jets_follow_the_stick_and_the_gap() {
    let stick = Vec3::new(1.0, 0.0, 0.0);
    assert_eq!(demand(stick, None), stick);
    let mut ship = Ship::at_rest(
        Frame::Surface(BodyId::default()),
        DVec3::Y * 6.0e6,
        DQuat::IDENTITY,
    );
    assert_eq!(demand(Vec3::ZERO, Some(&ship)), Vec3::ZERO);
    ship.spin = DVec3::new(0.0, 0.0, 0.6);
    assert_eq!(demand(Vec3::ZERO, Some(&ship)), Vec3::new(0.0, 0.0, -1.0));
    ship.spin = DVec3::new(0.7700000000000001, 0.0, 0.0);
    let held = demand(Vec3::X * 0.7, Some(&ship));
    assert!(held.x.abs() < 0.3, "{held}");
}

/// Main engine gimbal tilts physically with pitch, yaw and differential roll within +/- 10 degrees,
/// while lift/RCS plumes stay fixed and boost adds a subtle high-frequency thrust shimmer.
#[test]
fn main_exhaust_gimbals_within_ten_degrees() {
    let all = jets();
    let mains: Vec<_> = all.iter().filter(|jet| jet.kind == Kind::Main).collect();
    assert_eq!(plume_rotation(mains[0], Vec3::ZERO), Quat::IDENTITY);
    assert!((plume_rotation(mains[0], Vec3::X) * Vec3::Z).y > 0.1);
    assert!((plume_rotation(mains[0], Vec3::Y) * Vec3::Z).x < -0.1);
    assert!((plume_rotation(mains[0], Vec3::Z) * Vec3::Z).y > 0.1);
    assert!((plume_rotation(mains[1], Vec3::Z) * Vec3::Z).y < -0.1);
    let cmds = [Vec3::ONE, Vec3::splat(-4.0), Vec3::new(3.0, -2.0, 5.0)];
    for (jet, cmd) in mains
        .iter()
        .flat_map(|j| cmds.iter().map(move |c| (*j, *c)))
    {
        let angle = plume_rotation(jet, cmd).angle_between(Quat::IDENTITY);
        assert!(angle <= GIMBAL_MAX + 1.0e-5, "{angle} > {GIMBAL_MAX}");
    }
    let lift_jet = all.iter().find(|jet| jet.kind == Kind::Lift).expect("lift");
    assert_eq!(
        plume_rotation(lift_jet, Vec3::ONE),
        Quat::from_rotation_arc(Vec3::Z, lift_jet.dir)
    );
    let boost = |main| Exhaust {
        main,
        ..Exhaust::default()
    };
    assert_eq!(shimmer(mains[0], &boost(1.0), 0.25), Vec3::ONE);
    assert_ne!(
        shimmer(mains[0], &boost((BOOST as f32).sqrt()), 0.25),
        Vec3::ONE
    );
}
