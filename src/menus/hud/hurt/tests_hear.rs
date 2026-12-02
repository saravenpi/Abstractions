//! Tests of what is heard: only blows on the robot of this machine show, a guarded one in white
//! and a dodged one not at all, and a heavy blow that harms reddens the edge.

use std::f32::consts::FRAC_PI_2;

use bevy::ecs::message::Messages;
use bevy::ecs::system::RunSystemOnce;
use bevy::prelude::*;

use super::felt::Felt;
use super::hear::hear;
use super::rig::near;
use crate::avatar::Avatar;
use crate::combat::{Blow, Evade, Hit, Weight};
use crate::condition::{Condition, Part};
use crate::player::Player;
use crate::render::GameCamera;
use crate::ui::theme;

/// Returns a world with the robot of this machine upright at the origin, a camera looking down
/// -Z, an attacker standing 4 m to its right, an animal elsewhere, and no blow yet.
fn world() -> (World, Entity, Entity, Entity) {
    let mut world = World::new();
    world.init_resource::<Messages<Hit>>();
    world.init_resource::<Messages<Evade>>();
    world.init_resource::<Condition>();
    world.init_resource::<Felt>();
    let player = world.spawn(Player).id();
    let body = world
        .spawn((Avatar, ChildOf(player), GlobalTransform::IDENTITY))
        .id();
    world.spawn((GameCamera, GlobalTransform::IDENTITY));
    let foe = world
        .spawn(GlobalTransform::from_translation(Vec3::X * 4.0))
        .id();
    let animal = world.spawn(GlobalTransform::IDENTITY).id();
    (world, body, foe, animal)
}

/// Returns a blow by `by` on `on` from the right, of `weight`, `guarded` or not.
fn blow(by: Entity, on: Entity, weight: Weight, guarded: bool) -> Hit {
    Hit {
        by,
        on,
        at: Vec3::Y,
        normal: Vec3::X,
        blow: Blow::Slash,
        weight,
        joules: 100.0,
        guarded,
        broke: false,
        killed: false,
    }
}

/// Returns the arcs that show.
fn arcs(world: &World) -> Vec<super::mark::Mark> {
    world
        .resource::<Felt>()
        .marks
        .iter()
        .flatten()
        .copied()
        .collect()
}

/// A dodge sends no hit and shows nothing, a blow on another body shows nothing, and a blocked
/// blow on the robot shows one white arc on the right with no red edge.
#[test]
fn only_blows_on_this_robot_show_and_a_guarded_one_is_white() {
    let (mut world, body, foe, animal) = world();
    world.write_message(Evade::Dodge { by: body });
    world.write_message(blow(body, animal, Weight::Heavy, false));
    world.run_system_once(hear).unwrap();
    assert!(
        arcs(&world).is_empty(),
        "a dodge or a blow elsewhere showed"
    );
    world.write_message(blow(foe, body, Weight::Heavy, true));
    world.run_system_once(hear).unwrap();
    let shown = arcs(&world);
    assert_eq!(shown.len(), 1);
    assert!(shown[0].guarded);
    assert_eq!(shown[0].colour(), theme::TEXT);
    near(shown[0].bearing, FRAC_PI_2);
    assert_eq!(world.resource::<Felt>().veil, 0.0);
}

/// A heavy blow that took integrity shows a red arc toward the attacker and the red edge.
#[test]
fn a_heavy_blow_that_harms_reddens_the_edge() {
    let (mut world, body, foe, _) = world();
    world
        .resource_mut::<Condition>()
        .hurt(Part::Torso, 1e9, true);
    world.write_message(blow(foe, body, Weight::Crushing, false));
    world.run_system_once(hear).unwrap();
    let shown = arcs(&world);
    assert_eq!(shown.len(), 1);
    assert_eq!(shown[0].colour(), theme::DANGER);
    assert!(world.resource::<Felt>().veil > 0.0);
}
