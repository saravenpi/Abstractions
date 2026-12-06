//! Tests of the beam of the mining laser: the spot follows the diffraction limit, the laser mines
//! fast close and less with range, it boils water and melts or sublimates ice by their latent
//! heat, and the laser and the collector spend what their specs say.

use super::tune::{LASER_DRAW, LASER_EFFICIENCY, MIRROR, WAVELENGTH};
use super::{Budget, Fitting, Mount, boiled, light, reach, spalled, spot, thawed};

/// A 1 µm beam from a 1 m mirror makes a spot about 24 cm across at 100 km, ten times wider at ten
/// times the range.
#[test]
fn the_spot_follows_the_diffraction_limit() {
    let near = spot(1.0e-6, 1.0, 100_000.0);
    assert!((near - 0.244).abs() < 1e-3, "{near}");
    let far = spot(1.0e-6, 1.0, 1_000_000.0);
    assert!((far / near - 10.0).abs() < 1e-3);
}

/// Close in nearly all the light spalls rock; the rate falls with range and is gone at the reach,
/// which lies between one and ten kilometres.
#[test]
fn the_laser_mines_fast_close_and_not_past_its_reach() {
    let watts = light();
    assert_eq!(watts, LASER_DRAW * LASER_EFFICIENCY);
    let (close, mid) = (spalled(watts, 10.0), spalled(watts, reach() * 0.7));
    assert!(close > 0.99 * spalled(watts, 0.0));
    assert!(mid < close * 0.6 && mid > 0.0, "{mid} {close}");
    assert_eq!(spalled(watts, reach() * 1.01), 0.0);
    assert!((1_000.0..10_000.0).contains(&reach()), "{}", reach());
    let edge = spot(WAVELENGTH, MIRROR, reach());
    assert!(edge > 0.01 && edge < 0.1, "{edge}");
}

/// The laser draws its power and makes the heat its light does not carry away; it fits a turret.
/// The collector makes heat of all it draws. Only the laser is fired.
#[test]
fn the_laser_and_the_collector_spend_their_budgets() {
    let laser = Fitting::MiningLaser.spec();
    assert_eq!(laser.power, LASER_DRAW);
    assert!((laser.heat - LASER_DRAW * (1.0 - LASER_EFFICIENCY)).abs() < 1.0);
    assert!(Fitting::MiningLaser.fits(Mount::Turret));
    let collector = Fitting::Collector.spec();
    assert_eq!(collector.heat, collector.power);
    assert!(Fitting::MiningLaser.fired() && !Fitting::Collector.fired());
    let fitted = Budget::of([Fitting::MiningLaser]);
    assert!(fitted.power_left() > 0.0);
    assert!(fitted.heat_left() < 0.0);
    let cooled = Budget::of([Fitting::MiningLaser, Fitting::Radiator]);
    assert!(cooled.heat_left() > 0.0);
}

/// One laser, 15 kW of light, boils about 5.7 g of sea water a second, melts about 39 g of ice
/// under air and sublimates about 5.2 g in a vacuum.
#[test]
fn the_laser_boils_water_and_thaws_ice_by_latent_heat() {
    let watts = light();
    let near = |got: f32, want: f32| (got / want - 1.0).abs() < 0.02;
    assert!(near(boiled(watts), 5.74e-3), "{}", boiled(watts));
    assert!(near(thawed(watts, 1.0), 3.92e-2), "{}", thawed(watts, 1.0));
    assert!(near(thawed(watts, 0.0), 5.21e-3), "{}", thawed(watts, 0.0));
}
