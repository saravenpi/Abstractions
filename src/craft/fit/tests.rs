//! Tests of the fittings: radiators follow Stefan-Boltzmann, budgets add up, and each fitting goes
//! only on the mounts that bear it.

use abstractions_net::chest::HOLD_CARGO;

use super::tune::{BASE_CARGO, BAY_CARGO, REACTOR};
use super::{Budget, Fitting, Mount, POINTS, radiated};

/// One black face of a square metre sheds about 3.5 kW at 500 K and 57 kW at 1,000 K.
#[test]
fn radiators_follow_the_fourth_power() {
    assert!((radiated(1.0, 500.0) - 3_544.0).abs() < 5.0);
    assert!((radiated(1.0, 1_000.0) - 56_704.0).abs() < 50.0);
    let ratio = radiated(1.0, 1_000.0) / radiated(1.0, 500.0);
    assert!((ratio - 16.0).abs() < 1e-3);
}

/// The bare hull has power to spare and sheds the heat it makes.
#[test]
fn bare_hull_balances() {
    let bare = Budget::bare();
    assert_eq!((bare.mass, bare.cargo), (0.0, BASE_CARGO));
    assert_eq!(bare.power_left(), REACTOR);
    assert!(bare.heat_left() > 0.0);
}

/// A radiator weighs, draws its pump and sheds more than the hull does on its own; a hot one
/// sheds more from half the area.
#[test]
fn radiators_spend_mass_and_power_for_heat() {
    let cool = Fitting::Radiator.spec();
    let hot = Fitting::HotRadiator.spec();
    assert!(cool.mass > 0.0 && cool.power > 0.0);
    assert!(cool.shed > 20_000.0);
    assert!(hot.shed > 4.0 * cool.shed);
    let fitted = Budget::of([Fitting::Radiator]);
    assert!(fitted.heat_left() > Budget::bare().heat_left());
    assert!(fitted.power_left() < Budget::bare().power_left());
}

/// Each cargo bay adds its slots and its mass, and the hold never passes its last slot.
#[test]
fn bays_add_cargo_up_to_the_hold() {
    let two = Budget::of([Fitting::CargoBay, Fitting::CargoBay]);
    assert_eq!(two.cargo, BASE_CARGO + 2 * BAY_CARGO);
    assert_eq!(two.mass, 2.0 * Fitting::CargoBay.unit_mass());
    let many = Budget::of([Fitting::CargoBay; 20]);
    assert_eq!(many.cargo, HOLD_CARGO);
}

/// A cargo bay goes on a fixed mount only; a radiator also on a turret.
#[test]
fn fittings_go_where_they_are_borne() {
    assert!(Fitting::CargoBay.fits(Mount::Fixed));
    assert!(!Fitting::CargoBay.fits(Mount::Turret));
    assert!(Fitting::Radiator.fits(Mount::Turret));
    let turrets = POINTS.iter().filter(|p| p.mount == Mount::Turret).count();
    assert!(turrets > 0 && turrets < POINTS.len());
}
