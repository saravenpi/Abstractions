//! Tests of breaking with the left mouse button held: the game asks for a blow every frame the
//! button stays down, and the knap paces them, one at a time, each one breaking when it lands. Let
//! go, and the blows stop after the one under way. A placed chest is broken the same way.

use std::time::Duration;

use bevy::ecs::message::Messages;
use bevy::prelude::*;
use bevy::time::TimeUpdateStrategy;

use super::super::super::Avatar;
use super::knap;
use super::tune::KNAP;
use crate::craft::pack::{Forage, Foraged, HarvestTarget, Knock, Knocked};
use crate::player::Player;
use crate::sim::PlayerId;
use crate::world::rocks::{Plant, Rock, RockId};

/// Frames per second of the test app.
const FPS: f32 = 60.0;

/// Where the target is struck, in render space: ahead of the robot at the origin.
const AT: Vec3 = Vec3::new(0.0, -0.4, -1.0);

/// Returns an app that runs the knap at a steady frame rate, with the local robot standing at the
/// origin.
fn app() -> App {
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_secs_f32(
            1.0 / FPS,
        )))
        .add_message::<Knock>()
        .add_message::<Knocked>()
        .add_message::<Forage>()
        .add_message::<Foraged>()
        .add_systems(
            Update,
            (knap::start, knap::start_forage, knap::knap).chain(),
        );
    let player = app.world_mut().spawn((Player, PlayerId::LOCAL)).id();
    app.world_mut()
        .spawn((Avatar, GlobalTransform::default(), ChildOf(player)));
    app
}

/// The rock of the test.
const ROCK: Rock = Rock {
    id: RockId(4),
    plant: Plant::Rock,
    scale: 1.0,
    at: Vec3::ZERO,
    mid: Vec3::new(0.0, 0.45, 0.0),
    left: 1.0,
    stone: None,
};

/// Holds the button for `held` frames out of `frames`, asking with `ask` each frame it is down, and
/// returns the frames on which a blow landed, as `landed` counts them.
fn hold(
    app: &mut App,
    (held, frames): (usize, usize),
    ask: fn(&mut World),
    landed: fn(&mut World) -> usize,
) -> Vec<usize> {
    let mut came = Vec::new();
    for frame in 0..frames {
        if frame < held {
            ask(app.world_mut());
        }
        app.update();
        came.extend(std::iter::repeat_n(frame, landed(app.world_mut())));
    }
    came
}

/// Asks for a blow at the rock.
fn knock(world: &mut World) {
    world.write_message(Knock { rock: ROCK, at: AT });
}

/// Returns how many blows reached the rock this frame.
fn knocked(world: &mut World) -> usize {
    world.resource_mut::<Messages<Knocked>>().drain().count()
}

/// Two seconds held on a rock break a piece at each blow, one blow after the other, never two at
/// once; let go, and nothing more breaks once the blow under way has landed.
#[test]
fn holding_the_button_breaks_blow_after_blow() {
    let mut app = app();
    let held = (2.0 * FPS) as usize;
    let came = hold(&mut app, (held, held + FPS as usize), knock, knocked);
    let blow = (KNAP.iter().sum::<f32>() * FPS) as usize;
    assert!((3..=4).contains(&came.len()), "{came:?}");
    assert!(
        came.windows(2).all(|pair| pair[1] - pair[0] + 2 >= blow),
        "{came:?}"
    );
    assert!(came.iter().all(|frame| *frame < held + blow), "{came:?}");
}

/// A click, a press of one frame, still strikes once and breaks one piece.
#[test]
fn a_click_breaks_once() {
    let mut app = app();
    let came = hold(&mut app, (1, FPS as usize), knock, knocked);
    assert_eq!(came.len(), 1, "{came:?}");
}

/// A placed chest held on is struck as a rock is, and the blow that lands names it, so it breaks.
#[test]
fn a_placed_prop_breaks_when_the_blow_lands() {
    let mut app = app();
    let contact = ((KNAP[0] + KNAP[1]) * FPS) as usize;
    let smash = |world: &mut World| {
        let target = HarvestTarget::Prop(7);
        _ = world.write_message(Forage { target, at: AT });
    };
    let smashed = |world: &mut World| {
        let mut landed = world.resource_mut::<Messages<Foraged>>();
        let prop = |blow: &Foraged| blow.target == HarvestTarget::Prop(7);
        landed.drain().filter(prop).count()
    };
    let came = hold(&mut app, (contact + 2, contact + 4), smash, smashed);
    assert_eq!(came.len(), 1, "{came:?}");
    assert!(came[0] + 3 >= contact && came[0] <= contact + 3, "{came:?}");
}
