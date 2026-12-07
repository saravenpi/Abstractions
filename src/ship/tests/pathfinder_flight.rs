//! Headless flight regression tests for departure-orbit detours and UI persistence.

use bevy::math::{DQuat, DVec3};
use bevy::prelude::{App, NextState};

use super::pathfinder::{clear_neighbour, flight_app, fly_to};
use crate::computer::{Computer, Target};
use crate::ship::body::Ship;
use crate::ship::pilot::{Autopilot, Phase};
use crate::ship::steer::waypoint;
use crate::ship::warp::Warp;
use crate::ship::wells::Well;
use crate::space::Frame;
use crate::universe::{BodyId, Universe};

/// Places a ship in a circular departure orbit at `1.127 * lock`, `deg` degrees from behind `home`
/// relative to `target`.
fn orbit_ship(universe: &Universe, home: BodyId, target: BodyId, deg: f64) -> (Ship, f64) {
    let planet = universe.planet(home);
    let well = Well::planet(&planet, 0.0);
    let dir = (universe.planet_position(target, 0.0) - well.pos).normalize();
    let side = dir.any_orthonormal_vector();
    let radius = well.lock * 1.127;
    let angle = deg.to_radians();
    let radial = (-dir * angle.cos() + side * angle.sin()).normalize();
    let tangent = radial.cross(DVec3::Y).try_normalize().unwrap_or(side);
    let mut ship = Ship::at_rest(
        Frame::System(home.star),
        well.pos + radial * radius,
        DQuat::IDENTITY,
    );
    ship.vel = well.vel + tangent * (planet.mu() / radius).sqrt();
    (ship, well.lock)
}

/// From the departure orbit (`1.127 * lock`) behind the planet (`theta = 0, 10, 20 deg`), a route
/// takes 2 spools total, never drops below `1.10 * lock`, and never re-enters `Phase::Climbing`.
#[test]
fn departure_orbit_behind_planet_takes_two_spools_without_reclimb() {
    let universe = Universe::new(7);
    let home = universe.home();
    let target = clear_neighbour(&universe, home);
    for deg in [0.0_f64, 10.0, 20.0] {
        let (ship, lock) = orbit_ship(&universe, home, target, deg);
        let mut app = flight_app(universe, ship, &format!("dep-{deg}"));
        let (spools, min_dist, climbed) = fly_to(&mut app, home, Target::Body(target), 12_000);
        assert_eq!(spools, 2, "theta {deg}: {spools} spools");
        assert!(min_dist > lock * 1.10, "theta {deg}: min {min_dist}");
        assert!(!climbed, "theta {deg}: entered Climbing");
    }
}

/// From the departure orbit (`1.127 * lock`) at `theta = 80..89 deg`, `waypoint()` returns `None`
/// and the flight takes 1 spool with no detour.
#[test]
fn departure_orbit_clear_target_takes_one_spool() {
    let universe = Universe::new(7);
    let home = universe.home();
    let target = clear_neighbour(&universe, home);
    let well = Well::planet(&universe.planet(home), 0.0);
    let dest = universe.planet_position(target, 0.0);
    for deg in 80..=89 {
        let (ship, _) = orbit_ship(&universe, home, target, f64::from(deg));
        assert_eq!(waypoint(&[well], ship.pos, dest, None), None, "deg {deg}");
    }
    let (ship, lock) = orbit_ship(&universe, home, target, 85.0);
    let mut app = flight_app(universe, ship, "dep-clear");
    let (spools, min_dist, climbed) = fly_to(&mut app, home, Target::Body(target), 12_000);
    assert_eq!(spools, 1, "{spools} spools");
    assert!(min_dist > lock * 1.10, "min {min_dist}");
    assert!(!climbed);
}

/// Advances `app` until the autopilot cruises on `target`.
fn reach_cruise(app: &mut App, target: Target) {
    app.world_mut().resource_mut::<Autopilot>().engage(target);
    for _ in 0..3000 {
        app.update();
        if app.world().resource::<Autopilot>().phase() == Phase::Cruising {
            return;
        }
    }
    panic!("did not reach cruise");
}

/// Opens the board computer for 10 frames and asserts the ship keeps its detour waypoint and warp.
fn hold_open_ui(app: &mut App) {
    assert!(app.world().resource::<Autopilot>().way.is_some());
    app.world_mut()
        .resource_mut::<NextState<Computer>>()
        .set(Computer::Open);
    for _ in 0..10 {
        app.update();
        let ship = app
            .world_mut()
            .query::<&Ship>()
            .single(app.world())
            .unwrap();
        assert!(
            matches!(ship.warp, Warp::Active { .. }),
            "dropped warp under UI"
        );
        assert!(
            app.world()
                .resource::<Autopilot>()
                .way_in(ship.frame)
                .is_some()
        );
    }
}

/// Opening the board computer (`!control`) mid-detour preserves `autopilot.way` and keeps warp active.
#[test]
fn opening_ui_mid_detour_preserves_waypoint_and_warp() {
    let universe = Universe::new(7);
    let home = universe.home();
    let target = clear_neighbour(&universe, home);
    let well = Well::planet(&universe.planet(home), 0.0);
    let dir = (universe.planet_position(target, 0.0) - well.pos).normalize();
    let pos = well.pos - dir * well.lock * 3.0;
    let mut ship = Ship::at_rest(Frame::System(home.star), pos, DQuat::IDENTITY);
    ship.vel = well.vel;
    let mut app = flight_app(universe, ship, "ui-detour");
    reach_cruise(&mut app, Target::Body(target));
    hold_open_ui(&mut app);
}
