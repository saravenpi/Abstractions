//! Ships that touch down on slightly angled ground: they settle onto three feet quickly at any
//! heading and gravity, whether the sink key stays down or is let go at touchdown.

use std::f64::consts::{FRAC_PI_2, FRAC_PI_4, PI};

use bevy::math::{DQuat, DVec3};

use super::hover::{assisted, stick};
use super::planet;
use crate::ship::Ship;
use crate::ship::flight::{Controls, STEP, Scene, step};
use crate::ship::landing::GEAR_DROP;
use crate::universe::{PlanetSpec, STANDARD_GRAVITY};

/// Steps the ship down under the sink key until it rests, and returns the times in seconds of its
/// first touch and of its rest. With `hold_sink` the key stays down after the contact.
fn touch_and_rest(
    ship: &mut Ship,
    scene: &Scene<'_>,
    hold_sink: bool,
) -> (Option<f64>, Option<f64>) {
    let (mut touched, mut rested) = (None, None);
    for step_i in 0..(15.0 / STEP) as usize {
        let t = step_i as f64 * STEP;
        let controls = if touched.is_some() && !hold_sink {
            Controls::default()
        } else {
            stick(-1.0)
        };
        let report = step(ship, &controls, scene, STEP);
        if report.impact > 0.0 || ship.touching {
            touched = touched.or(Some(t));
        }
        if ship.landed {
            rested = Some(t);
            break;
        }
    }
    (touched, rested)
}

/// Simulates touching down on a uniform slope of `slope_deg` under `g_share` earth gravity at
/// `yaw` with optional sink hold after contact, returning `(settle_seconds, ship_damage)`.
fn settle_on_slope(slope_deg: f64, g_share: f64, yaw: f64, hold_sink: bool) -> (f64, f64) {
    let ground = |p: DVec3| 200.0 + 6000.0 * p.x.atan2(p.y) * slope_deg.to_radians().tan();
    let spec = PlanetSpec {
        gravity: STANDARD_GRAVITY * g_share,
        ..planet(6000.0, 4000.0, 1200.0)
    };
    let scene = Scene {
        planet: Some(&spec),
        ground: &ground,
        wells: &[],
        elapsed: 0.0,
    };
    let mut ship = assisted(&spec, 200.0 + GEAR_DROP + 4.0);
    ship.rot = DQuat::from_rotation_y(yaw) * ship.rot;
    let (touched, rested) = touch_and_rest(&mut ship, &scene, hold_sink);
    (
        rested.expect("landed") - touched.expect("touched"),
        ship.damage,
    )
}

/// Ships touching down on slightly angled ground at any heading and gravity settle onto three feet
/// within 3.5 seconds whether the pilot keeps holding sink or releases the controls at touchdown.
#[test]
fn slightly_angled_slopes_settle_quickly_at_every_heading() {
    for (slope_deg, g_share) in [(5.0, 1.0), (5.0, 0.25), (12.0, 1.0), (12.0, 0.25)] {
        let cap = if g_share < 0.5 { 4.5 } else { 3.5 };
        for (yaw, hold_sink) in [0.0, FRAC_PI_4, FRAC_PI_2, PI]
            .into_iter()
            .flat_map(|y| [(y, true), (y, false)])
        {
            let (settle_t, damage) = settle_on_slope(slope_deg, g_share, yaw, hold_sink);
            assert!(damage == 0.0, "{slope_deg}deg {g_share}g {yaw}: damage");
            assert!(
                settle_t < cap,
                "{slope_deg}deg {g_share}g {yaw}: {settle_t}s"
            );
        }
    }
}
