//! Headless dives: the focus falls from high over the ground to just above it, slowly or fast, or
//! turns hard low over it, while the whole streaming chain runs with the morph, and a watch notes
//! every node and detail chunk on the screen at every frame. Nothing may pop: no factor moves faster
//! than a morph allows, no level is swapped for one in another shape, and no frame costs the chain
//! more than its budgets allow. No mesh the streamer builds has a Bevy morph target: the parent shape
//! rides in plain vertex attributes, mixed by the tag of the mesh.

mod flight;
mod shape;
mod watch;

use std::time::{Duration, Instant};

use bevy::math::DVec3;
use bevy::prelude::*;

use self::flight::{Flight, place};
use self::watch::{Cost, Watch};
use super::budget::{Budget, COVERED, PLAY};
use super::reach::Reach;
use super::tests_fly::rig::{Slow, rig};
use super::tests_fly::{STEP, quiet};
use super::tests_reach::resize;
use super::tests_stream::idle;
use super::{Chunks, FRAME_BUDGET};
use crate::space::Anchor;
use crate::world::{SpawnPoint, Terrain};

/// Radius in metres of the planet dived on: wide enough that 3 km over it stays under the
/// hand-over to the sky at 1.4 radii, so the quadtree draws the whole dive.
const RADIUS: f64 = 12_000.0;

/// Wall-clock frames per simulated frame: the test runs beside others that share its workers.
const WALL: f64 = 4.0;

/// Most processor milliseconds the chain may take in a frame of play: the shares of the budget
/// (chunks 1.5, nodes 1.0, swaps 0.5) stretched three times, one item past each, and the selection.
const FRAME_MILLIS: f64 = 16.0;

/// Largest share of the frames of a flight that may go past [`FRAME_MILLIS`]: a frame of the
/// test machine is now and then taken by something else.
const LONG_FRAMES: f64 = 0.01;

/// Most nodes that may get a mesh in one frame: the node budget stretched three times.
const BORN: usize = 24;

/// Most meshes that may be added in one frame: nodes, chunks with their props, grass and the
/// mesh that morphs them in, and the swaps.
const MESHES: usize = BORN + 3 * (FRAME_BUDGET * 3 + 12);

/// Puts the focus of `app` at `flight` and runs frames with the generous budget of a loading screen
/// until the streaming and every morph have caught up, then gives it the budget of play.
fn settle(app: &mut App, flight: &Flight) {
    app.insert_resource(Budget(COVERED));
    place(app, flight);
    let begun = Instant::now();
    app.update();
    while !(idle(app.world()) && quiet(app.world().resource::<Chunks>())) {
        assert!(begun.elapsed() < Duration::from_secs(300), "never settled");
        app.update();
        std::thread::sleep(Duration::from_millis(1));
    }
    app.insert_resource(Budget(PLAY));
}

/// Returns a world of [`RADIUS`] at the default render distance, settled with the focus at
/// `clearance` metres over the spawn, heading level.
fn start(clearance: f64) -> (App, Flight) {
    let mut app = rig();
    app.insert_resource(Reach::of(Some(4)))
        .insert_resource(Slow(WALL));
    resize(&mut app, RADIUS);
    let anchor = *app.world().resource::<Anchor>();
    let up = anchor
        .to_frame(app.world().resource::<SpawnPoint>().0)
        .normalize();
    let flight = Flight {
        up,
        heading: up.cross(DVec3::new(0.3, 0.1, 0.9)).normalize(),
        clearance,
        speed: 0.0,
        turn: 0.0,
    };
    settle(&mut app, &flight);
    (app, flight)
}

/// Flies `flight` for `frames` frames at the pace of a 60 Hz game, the height changed by
/// `climb(frame)` metres each frame, and notes every frame in `watch`.
fn fly(
    app: &mut App,
    flight: &mut Flight,
    frames: usize,
    climb: &dyn Fn(usize) -> f64,
    watch: &mut Watch,
) {
    for k in 0..frames {
        let terrain = app.world().resource::<Terrain>().clone();
        flight.step(&terrain, STEP, climb(k));
        place(app, flight);
        let begun = Instant::now();
        app.update();
        watch.look(app.world(), STEP as f32);
        std::thread::sleep(Duration::from_secs_f64(STEP * WALL).saturating_sub(begun.elapsed()));
    }
}

/// Asserts that `watch` saw no pop, and that no frame cost more than the budgets allow, after
/// printing what the frames cost for whoever tunes the budgets.
fn assert_smooth(watch: &Watch, what: &str) {
    let costs = &watch.costs;
    let worst = |pick: fn(&Cost) -> f64| costs.iter().map(pick).fold(0.0, f64::max);
    let long = costs.iter().filter(|c| c.millis > FRAME_MILLIS).count() as f64;
    eprintln!(
        "{what}: {} frames, chain ms worst {:.2} mean {:.2}, nodes born worst {}, meshes worst {}, kB worst {:.0}",
        costs.len(),
        worst(|c| c.millis),
        costs.iter().map(|c| c.millis).sum::<f64>() / costs.len().max(1) as f64,
        worst(|c| c.born as f64),
        worst(|c| c.meshes as f64),
        worst(|c| c.bytes as f64) / 1024.0,
    );
    assert!(
        watch.pops.is_empty(),
        "{what}: {} pops, first {:?}",
        watch.pops.len(),
        &watch.pops[..watch.pops.len().min(8)]
    );
    assert!(
        long <= LONG_FRAMES * costs.len() as f64,
        "{what}: {long} frames past {FRAME_MILLIS} ms"
    );
    assert!(
        costs.iter().all(|c| c.born <= BORN),
        "{what}: more than {BORN} nodes in a frame"
    );
    assert!(
        costs.iter().all(|c| c.meshes <= MESHES && c.targets == 0),
        "{what}: more than {MESHES} meshes in a frame, or one with a Bevy morph target"
    );
}

/// A dive from 3 km to 20 m over the ground in 10 s, 297 m/s down and 100 m/s along, then level
/// flight for 3 s, and the dive again at 300 m/s along: every level of the quadtree on the way down
/// gives way to the next only once it shows its own shape, and the detail chunks come in from the
/// shape of their leaf.
#[test]
fn a_fast_dive_pops_nothing() {
    let (mut app, mut flight) = start(3000.0);
    for along in [100.0, 300.0] {
        flight.speed = along;
        let mut watch = Watch::default();
        let down = (flight.clearance - 20.0) / 600.0;
        fly(&mut app, &mut flight, 600, &|_| -down, &mut watch);
        fly(&mut app, &mut flight, 180, &|_| 0.0, &mut watch);
        assert_smooth(&watch, &format!("dive at {along} m/s along"));
        flight.clearance = 3000.0;
        settle(&mut app, &flight);
    }
}

/// A slow descent from 400 m to 20 m at 25 m/s, drifting at 10 m/s: the calm pace builds every
/// level of the detail chunks, and each comes in from the shape it replaces.
#[test]
fn a_slow_descent_pops_nothing() {
    let (mut app, mut flight) = start(400.0);
    flight.speed = 10.0;
    let mut watch = Watch::default();
    fly(&mut app, &mut flight, 912, &|_| -25.0 * STEP, &mut watch);
    fly(&mut app, &mut flight, 240, &|_| 0.0, &mut watch);
    assert_smooth(&watch, "slow descent");
}

/// A hard turn at 50 m over the ground at 150 m/s: what comes into view and what goes behind
/// splits and merges at a fast pace, and every merge still waits for its children.
#[test]
fn a_fast_turn_low_pops_nothing() {
    let (mut app, mut flight) = start(50.0);
    flight.speed = 150.0;
    flight.turn = 0.5;
    let mut watch = Watch::default();
    fly(&mut app, &mut flight, 300, &|_| 0.0, &mut watch);
    assert_smooth(&watch, "fast turn at 50 m");
}
