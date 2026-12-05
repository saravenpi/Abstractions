//! Tests of taking by walking over: a heap dropped beside a robot that stands still stays on the
//! ground through the wait, then flies in and is taken once; a pack without room leaves it lying
//! and says why once, not every frame.

use std::time::Duration;

use bevy::ecs::message::Messages;
use bevy::math::DVec3;
use bevy::prelude::*;
use bevy::time::TimeUpdateStrategy;

use super::magnet::{Pull, magnet};
use super::tests_round::worn_pack;
use super::{Ground, Lies, Note, Shed, lying, shed_stack};
use crate::craft::pack::{Burden, Pack};
use crate::craft::stage::earth;
use crate::player::Player;
use crate::space::Clock;
use crate::universe::BodyId;

/// Universe time at which the heap of the test is put down, in seconds.
const DROPPED: f64 = 100.0;

/// Returns an app with a robot standing at the origin and, 1.3 m from its middle, the first heap
/// of the test pack put down at [`DROPPED`], with `burden` on the robot. Also the mass of the heap.
fn app(burden: Burden) -> (App, f32) {
    let (mut pack, _) = worn_pack();
    let mut shed = Shed::default();
    shed_stack(&mut pack, &mut shed, 0, 1.0);
    let thing = shed.0.pop().expect("a heap");
    let at = (BodyId::default(), DVec3::new(0.0, 6_400_000.0, 0.0));
    let record = lying(&thing, at, &earth(), DROPPED).expect("a record");
    let mut ground = Ground::default();
    ground.put(record, thing, &mut pack);
    let laid = ground.pile.lying[0].clone();
    let mut app = App::new();
    let step = TimeUpdateStrategy::ManualDuration(Duration::from_millis(16));
    app.add_plugins(MinimalPlugins)
        .insert_resource(step)
        .insert_resource(ground)
        .insert_resource(pack)
        .insert_resource(burden)
        .init_resource::<Shed>()
        .insert_resource(Clock { seconds: DROPPED })
        .add_message::<Note>()
        .add_systems(Update, magnet);
    app.world_mut().spawn((Player, Transform::default()));
    let lies = Lies {
        id: laid.id,
        mass: laid.mass,
        name: "bone",
        rise: 0.0,
    };
    let beside = Transform::from_xyz(1.0, -0.83, 0.0);
    app.world_mut().spawn((lies, beside));
    (app, laid.mass)
}

/// Runs `frames` frames of `app` at universe time `seconds`, and returns how many lines the banner
/// was told.
fn run(app: &mut App, seconds: f64, frames: usize) -> usize {
    app.world_mut().resource_mut::<Clock>().seconds = seconds;
    let mut said = 0;
    for _ in 0..frames {
        app.update();
        said += app
            .world_mut()
            .resource_mut::<Messages<Note>>()
            .drain()
            .count();
    }
    said
}

/// Returns the mass of the heaps in the pack of `app`, in kilograms.
fn carried(app: &App) -> f32 {
    app.world()
        .resource::<Pack>()
        .stacks
        .iter()
        .map(|s| s.mass)
        .sum()
}

/// A heap dropped beside a robot that stands still for 1.5 s stays on the ground; after the wait
/// it flies in and the pack gains it once.
#[test]
fn a_drop_waits_then_is_taken_once() {
    let (mut app, mass) = app(Burden::default());
    let before = carried(&app);
    assert_eq!(run(&mut app, DROPPED + 1.5, 30), 0);
    assert_eq!(app.world().resource::<Ground>().pile.lying.len(), 1);
    let mut pulls = app.world_mut().query::<&Pull>();
    assert_eq!(pulls.iter(app.world()).count(), 0);
    assert_eq!(run(&mut app, DROPPED + 2.5, 30), 0);
    assert!(app.world().resource::<Ground>().pile.lying.is_empty());
    assert!((carried(&app) - before - mass).abs() < 1e-4);
    run(&mut app, DROPPED + 3.0, 30);
    assert!((carried(&app) - before - mass).abs() < 1e-4);
    let mut drawn = app.world_mut().query::<&Lies>();
    assert_eq!(drawn.iter(app.world()).count(), 0);
}

/// A robot that carries all it can leaves the heap on the ground, and the banner says so once.
#[test]
fn a_full_pack_leaves_it_and_says_so_once() {
    let mut full = Burden::default();
    full.load = full.capacity;
    let (mut app, _) = app(full);
    assert_eq!(run(&mut app, DROPPED + 3.0, 60), 1);
    assert_eq!(app.world().resource::<Ground>().pile.lying.len(), 1);
}
