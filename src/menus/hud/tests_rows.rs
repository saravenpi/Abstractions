//! Tests of the instrument rows: the warp and glide speeds, the rows of an orbit, and the
//! lift-off margin a ship reads before it lands.

use super::context::{Context, shown};
use super::crew::{HOLDS_SHIP, too_heavy};
use super::flight::{Flight, Gauge, reading};
use crate::ship::{ShipTelemetry, WarpState};
use crate::space::Frame;
use crate::universe::{BodyId, StarId};

/// Returns the instruments of a ship flying in the space of a star.
fn flying() -> Flight {
    Flight {
        telemetry: ShipTelemetry {
            altitude_ground: 1240.0,
            orbital_speed: 7_800.0,
            throttle: 0.65,
            landed: false,
            frame: Frame::System(StarId::default()),
            apoapsis: Some(52_000.0),
            periapsis: Some(-1_200.0),
            ..ShipTelemetry::default()
        },
        ..Flight::default()
    }
}

/// The warp speed replaces the speed in warp, and a gliding body reads its own height and air
/// speed, not the ship's.
#[test]
fn warp_and_glide_speeds_replace_the_ship_speed() {
    let mut flight = flying();
    flight.telemetry.warp = WarpState::Active(2.0e10);
    assert_eq!(
        reading(Gauge::Speed, &flight).unwrap(),
        "66.7 x light speed warp"
    );
    let gliding = Flight {
        glide: Some((812.0, 41.0)),
        ..Flight::default()
    };
    assert_eq!(reading(Gauge::Altitude, &gliding).unwrap(), "812 m");
    assert_eq!(reading(Gauge::Speed, &gliding).unwrap(), "41 m/s air");
}

/// The rows the context shows for a ship in orbit are exactly altitude, speed, throttle,
/// stabiliser, highest and lowest point, in that order. Of the eleven rows, the gear, the
/// lift-off margin, the headlight, the course and the laser are left out: in orbit there is no
/// ground to land on or to light, no course is set and no laser is fitted.
#[test]
fn the_orbit_rows_are_the_spec_rows() {
    let flight = flying();
    let rows: Vec<&str> = Gauge::ALL
        .into_iter()
        .filter(|(gauge, _)| shown(Context::ShipOrbit).contains(gauge.element()))
        .filter(|(gauge, _)| reading(*gauge, &flight).is_some())
        .map(|(_, name)| name)
        .collect();
    assert_eq!(
        rows,
        [
            "Altitude",
            "Speed",
            "Throttle",
            "Stabiliser",
            "Highest point",
            "Lowest point"
        ]
    );
    assert_eq!(Gauge::ALL.len(), 11);
    assert!(!shown(Context::ShipOrbit).contains(Gauge::Headlight.element()));
}

/// In the air of a world the lift-off row reads how many times its weight the lift nozzles lift
/// there, or that the world would hold the ship, and the line warns before it lands. Landed, the
/// row is gone and the line says how much it is over.
#[test]
fn the_lift_off_margin_shows_before_landing() {
    let air = |margin: f64, landed: bool| Flight {
        telemetry: ShipTelemetry {
            frame: Frame::Surface(BodyId::default()),
            landed,
            margin: Some(margin),
            ..ShipTelemetry::default()
        },
        ..Flight::default()
    };
    assert!(shown(Context::ShipAir).contains(Gauge::Lift.element()));
    assert_eq!(
        reading(Gauge::Lift, &air(1.384, false)).as_deref(),
        Some("1.38 x weight")
    );
    assert_eq!(
        reading(Gauge::Lift, &air(0.7, false)).as_deref(),
        Some("too heavy")
    );
    assert_eq!(reading(Gauge::Lift, &air(1.384, true)), None);
    assert_eq!(reading(Gauge::Lift, &flying()), None);
    assert_eq!(too_heavy(1200.0, false).as_deref(), Some(HOLDS_SHIP));
    assert!(too_heavy(1200.0, true).is_some_and(|words| words.ends_with("over")));
    assert_eq!(too_heavy(0.0, false), None);
}
