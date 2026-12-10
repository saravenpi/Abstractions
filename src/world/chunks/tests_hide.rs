//! Tests that the horizon pass never hides a fading coarse node abruptly, before its fade ends.

use bevy::ecs::world::CommandQueue;
use bevy::prelude::*;

use super::dither::Way;
use super::horizon::{Bounds, hide};
use super::nodes::Node;

/// Runs the horizon hide of `chunk` for the fade `way` and applies its commands to `world`.
fn hide_at_horizon(world: &mut World, chunk: &mut Node, way: Option<Way>) {
    let mut queue = CommandQueue::default();
    let mut commands = Commands::new(&mut queue, world);
    hide(&mut commands, chunk, true, way);
    queue.apply(world);
}

/// A fading-out coarse node is never hidden abruptly by the horizon pass before its fade finishes.
#[test]
fn fading_node_is_not_hidden_by_horizon() {
    let mut world = World::new();
    let entity = world.spawn(Visibility::Inherited).id();
    let mut chunk = Node {
        entity,
        visible: true,
        bounds: Bounds::WHOLE,
        beyond: false,
        shadowless: false,
        morph: None,
        relief: None,
    };
    for way in [Some(Way::Hide), Some(Way::Leave)] {
        hide_at_horizon(&mut world, &mut chunk, way);
        assert!(!chunk.beyond);
        assert_eq!(
            *world.get::<Visibility>(entity).unwrap(),
            Visibility::Inherited
        );
    }
    hide_at_horizon(&mut world, &mut chunk, None);
    assert!(chunk.beyond);
    assert_eq!(
        *world.get::<Visibility>(entity).unwrap(),
        Visibility::Hidden
    );
}
