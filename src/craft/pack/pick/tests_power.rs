//! Tests of the electric breaker: it weighs what its recipe takes and the robot carries it, a cell
//! runs it under twenty seconds, it breaks tens of litres of basalt a minute, where a pick breaks
//! crumbs a blow,
//! and its point is judged as a siderite pick while it runs.

use super::bite::{fracture, telling};
use super::power::{Bit, Drive};
use super::tier::{Breaker, mineral_tier};
use super::tune::{BREAKER_BLOW, BREAKER_DRAW, BREAKER_RATE};
use crate::audio::Outer;
use crate::craft::matter::{CELL_JOULES, Device, Mineral};
use crate::craft::pack::tune::CARRY;
use crate::craft::wield::Held;

/// The breaker weighs about 11 kg, its steel and its copper, under what the robot carries; a
/// breaker of the 30 kg class would not fit.
#[test]
fn the_breaker_is_carried() {
    let mass = Device::Breaker.unit_mass();
    assert!((11.0..11.5).contains(&mass), "{mass}");
    assert!(mass < CARRY && 29.1 > CARRY);
}

/// A cell of 31.5 kJ runs the breaker about 18.5 seconds, in which it puts about 12 kJ into the
/// ground: a minute of it breaks some 20 to 40 litres of basalt for a siderite point.
#[test]
fn a_cell_runs_the_breaker_seconds() {
    let seconds = CELL_JOULES / BREAKER_DRAW;
    assert!((18.0..19.0).contains(&seconds), "{seconds}");
    let power = BREAKER_BLOW * BREAKER_RATE;
    assert!((600.0..700.0).contains(&power), "{power}");
    let surplus = 3 - mineral_tier(Mineral::Basalt);
    let minute = telling(power * 60.0, surplus) / fracture(Outer::Stone, Mineral::Basalt);
    assert!((0.02..0.04).contains(&minute), "{minute}");
}

/// A running breaker breaks as a siderite pick, tier 3, whatever the hands hold; stopped, it is the
/// bare hands.
#[test]
fn a_running_breaker_is_a_siderite_point() {
    let held = Held::default();
    let on = Drive {
        on: true,
        ..Drive::default()
    };
    let running = Bit::of(&held, &on);
    assert_eq!(running.breaker, Breaker::Pick);
    assert_eq!(running.tier, 3);
    assert_eq!(Bit::of(&held, &Drive::default()).breaker, Breaker::Hands);
}
