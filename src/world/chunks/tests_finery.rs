//! Checks that the leaves of a near look follow the fade of their props, and are drawn again by Bevy whenever a
//! fade comes or goes, so they never keep a dithered pipeline with no range and vanish.

use bevy::camera::visibility::VisibilityRange;
use bevy::prelude::*;

use super::{Refined, match_leaves};
use crate::world::chunks::dither::{Way, range};

/// How many times the mesh of some leaves was marked changed.
#[derive(Resource, Default)]
struct Redrawn(usize);

/// Counts the leaves whose mesh changed since the last frame.
fn count(mut redrawn: ResMut<Redrawn>, changed: Query<(), (Changed<Mesh3d>, Without<Refined>)>) {
    redrawn.0 += changed.iter().count();
}

/// Returns an app that matches leaves to their props, with props fading in and their leaves after one frame,
/// the count of redrawn leaves set back to zero, then the props and the leaves.
fn rig() -> (App, Entity, Entity) {
    let mut app = App::new();
    app.init_resource::<Redrawn>();
    app.add_systems(Update, (match_leaves, count).chain());
    let leaf = app.world_mut().spawn(Mesh3d::default()).id();
    let refined = Refined {
        plain: Handle::default(),
        bounds: None,
        wood: Handle::default(),
        leaves: Some(leaf),
    };
    let props = app.world_mut().spawn((refined, range(Way::In, 3))).id();
    app.update();
    app.world_mut().resource_mut::<Redrawn>().0 = 0;
    (app, props, leaf)
}

/// Leaves take the range of their props, and lose it with their mesh marked changed when the fade ends.
#[test]
fn leaves_are_redrawn_when_their_fade_ends() {
    let (mut app, props, leaf) = rig();
    let held = app.world().entity(leaf).get::<VisibilityRange>().cloned();
    assert!(held == Some(range(Way::In, 3)));
    app.world_mut()
        .entity_mut(props)
        .remove::<VisibilityRange>();
    app.update();
    assert!(!app.world().entity(leaf).contains::<VisibilityRange>());
    assert_eq!(app.world().resource::<Redrawn>().0, 1);
}

/// A fade that moves on a level moves the leaves with it and keeps their pipeline.
#[test]
fn leaves_follow_each_level_of_a_fade() {
    let (mut app, props, leaf) = rig();
    app.world_mut().entity_mut(props).insert(range(Way::In, 9));
    app.update();
    let held = app.world().entity(leaf).get::<VisibilityRange>().cloned();
    assert!(held == Some(range(Way::In, 9)));
    assert_eq!(app.world().resource::<Redrawn>().0, 0);
}
