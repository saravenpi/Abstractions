//! Pathfinder geometry tests and headless flight helpers.

use std::time::Duration;

use bevy::input::InputPlugin;
use bevy::math::DVec3;
use bevy::prelude::*;
use bevy::state::app::StatesPlugin;
use bevy::time::TimeUpdateStrategy;

use super::rig::settings;
use crate::computer::{Computer, Target};
use crate::screens::{Screen, in_control};
use crate::ship::body::Ship;
use crate::ship::helm::{Helm, read};
use crate::ship::pilot::{Autopilot, Phase};
use crate::ship::sim::Pace;
use crate::ship::sky::Skies;
use crate::ship::steer::waypoint;
use crate::ship::warp::Warp;
use crate::ship::wells::Well;
use crate::ship::{Impact, ShipEvent, drive, route, sim};
use crate::space::{Clock, Location, Travel};
use crate::universe::{BodyId, Universe};

/// Seconds of one frame of the pathfinder flight tests.
pub(super) const DT: f64 = 1.0 / 30.0;

/// Advances universe clock by the frame time.
fn tick(time: Res<Time>, mut clock: ResMut<Clock>) {
    clock.seconds += time.delta_secs_f64();
}

/// Minimum distance from `point` to segment `from..to`.
pub(super) fn segment_min_dist(point: DVec3, from: DVec3, to: DVec3) -> f64 {
    let seg = to - from;
    let len_sq = seg.length_squared();
    if len_sq < 1.0e-12 {
        return point.distance(from);
    }
    let t = ((point - from).dot(seg) / len_sq).clamp(0.0, 1.0);
    point.distance(from + seg * t)
}

/// Registers the flight, computer and clock resources on `app`.
fn register_resources(app: &mut App, universe: Universe, tag: &str) {
    let dir = std::env::temp_dir().join(format!("abstractions-{tag}-{}", std::process::id()));
    let step = Duration::from_secs_f64(DT);
    let location = Location {
        body: default(),
        travel: Travel::InShip,
    };
    app.add_plugins((MinimalPlugins, StatesPlugin, InputPlugin))
        .insert_resource(TimeUpdateStrategy::ManualDuration(step))
        .insert_resource(settings(&dir))
        .insert_resource(universe)
        .insert_resource(location)
        .init_resource::<Clock>()
        .init_resource::<Autopilot>()
        .init_resource::<Skies>()
        .init_resource::<Helm>()
        .init_resource::<Pace>();
}

/// Builds a headless flight app with `helm::read` and the route/flight chain around `ship`.
pub(super) fn flight_app(universe: Universe, ship: Ship, tag: &str) -> App {
    let mut app = App::new();
    let systems = (
        in_control.pipe(read),
        route::fly,
        sim::survey,
        drive::drive,
        sim::simulate,
    );
    register_resources(&mut app, universe, tag);
    app.init_state::<Computer>()
        .insert_state(Screen::Gameplay)
        .add_message::<ShipEvent>()
        .add_message::<Impact>()
        .add_systems(First, tick)
        .add_systems(Update, systems.chain());
    app.world_mut().spawn(ship);
    app.update();
    app
}

/// Returns a target planet in `home`'s system whose line from `home` stays far from other bodies.
pub(super) fn clear_neighbour(universe: &Universe, home: BodyId) -> BodyId {
    let system = universe.system(home.star);
    let from = universe.planet_position(home, 0.0);
    let gap = |id: BodyId, to: DVec3| {
        system
            .planets
            .iter()
            .filter(|other| other.id != home && other.id != id)
            .map(|other| segment_min_dist(other.position(0.0), from, to))
            .fold(f64::INFINITY, f64::min)
    };
    system
        .planets
        .iter()
        .filter(|other| other.id != home)
        .max_by(|a, b| gap(a.id, a.position(0.0)).total_cmp(&gap(b.id, b.position(0.0))))
        .expect("another planet in home system")
        .id
}

/// Runs `app` up to `limit` frames toward `target`, returning `(spools, min_home_dist, climbed)`.
pub(super) fn fly_to(
    app: &mut App,
    home: BodyId,
    target: Target,
    limit: usize,
) -> (u32, f64, bool) {
    app.world_mut().resource_mut::<Autopilot>().engage(target);
    let (mut spools, mut min_dist, mut climbed, mut was_off) = (0, f64::INFINITY, false, true);
    for _ in 0..limit {
        app.update();
        let time = app.world().resource::<Clock>().seconds;
        let universe = app.world().resource::<Universe>();
        let home_pos = universe.planet_position(home, time);
        let ship = app
            .world_mut()
            .query::<&Ship>()
            .single(app.world())
            .unwrap()
            .clone();
        min_dist = min_dist.min(ship.pos.distance(home_pos));
        let phase = app.world().resource::<Autopilot>().phase();
        climbed |= phase == Phase::Climbing;
        spools += u32::from(was_off && matches!(ship.warp, Warp::Spooling { .. }));
        was_off = ship.warp == Warp::Off;
        if phase == Phase::Arrived {
            return (spools, min_dist, climbed);
        }
    }
    panic!("did not arrive within {limit} frames");
}

/// When a planet sits in front of a star, the nearer planet is chosen even when listed after the star.
#[test]
fn nearest_blocking_well_beats_slice_order() {
    let star = Well {
        pos: DVec3::new(80_000.0, 0.0, 0.0),
        vel: DVec3::ZERO,
        mu: 1.0,
        radius: 5000.0,
        lock: 5000.0,
        hill: f64::INFINITY,
    };
    let planet = Well {
        pos: DVec3::new(30_000.0, 0.0, 0.0),
        vel: DVec3::ZERO,
        mu: 1.0,
        radius: 2000.0,
        lock: 3000.0,
        hill: 1.0e6,
    };
    let from = DVec3::ZERO;
    let to = DVec3::new(150_000.0, 0.0, 0.0);
    let corner = waypoint(&[star, planet], from, to, None).expect("detour around planet");
    assert!(
        corner.x < 40_000.0,
        "wrapped star instead of planet: {corner}"
    );
    assert!(segment_min_dist(planet.pos, from, corner) > planet.lock * 1.5);
}

/// Close antipodal points on opposite sides of a planet take at most 3 legs with zero lock penetration.
#[test]
fn close_antipodal_points_use_bounded_legs_outside_lock() {
    let well = Well {
        pos: DVec3::ZERO,
        vel: DVec3::ZERO,
        mu: 1.0,
        radius: 1000.0,
        lock: 3000.0,
        hill: 1.0e6,
    };
    for (from, to) in [
        (DVec3::new(-4800.0, 0.0, 0.0), DVec3::new(4800.0, 50.0, 0.0)),
        (
            DVec3::new(-well.lock * 1.127, 0.0, 0.0),
            DVec3::new(well.lock * 1.127, 60.0, 0.0),
        ),
    ] {
        let (mut cur, mut legs) = (from, 0);
        while let Some(next_pt) = waypoint(&[well], cur, to, None) {
            legs += 1;
            assert!(legs <= 3, "excess legs: {legs}");
            assert!(segment_min_dist(well.pos, cur, next_pt) >= well.lock * 1.1);
            cur = next_pt;
        }
        legs += 1;
        assert!(legs <= 3, "excess legs: {legs}");
        assert!(segment_min_dist(well.pos, cur, to) >= well.lock * 1.1);
    }
}
