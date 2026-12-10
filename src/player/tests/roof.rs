//! Tests of a roof over the body: an overhead static roof neither hides missing ground from the walk
//! nor takes the rescue from the ground under the body.

use avian3d::prelude::*;
use bevy::prelude::*;

use super::lost::{sink, stage, standing, stranded};
use super::stage::body;
use crate::player::Player;
use crate::sim::{Intent, IntentOf, PlayerId};
use crate::world::Chunks;

/// Returns the entities of every rigid body that is not the player: the ground around it.
fn ground_bodies(app: &mut App) -> Vec<Entity> {
    let w = app.world_mut();
    w.query_filtered::<Entity, (With<RigidBody>, Without<Player>)>()
        .iter(w)
        .collect()
}

/// An overhead static roof neither suppresses bare-ground walking nor steals a ground rescue.
#[test]
fn an_overhead_roof_does_not_hide_missing_ground_or_steal_rescue() {
    let (mut app, height) = stage();
    app.insert_resource(Chunks::default());
    let ground = ground_bodies(&mut app);
    for &e in &ground {
        app.world_mut().entity_mut(e).insert(ColliderDisabled);
    }
    let roof = (RigidBody::Static, Collider::cuboid(20.0, 0.5, 20.0));
    app.world_mut()
        .spawn((roof, Transform::from_translation(Vec3::Y * (height + 3.0))));
    let intent = Intent::Move {
        forward: 1.0,
        strafe: 0.0,
    };
    for _ in 0..15 {
        app.world_mut().write_message(IntentOf {
            player: PlayerId::LOCAL,
            intent,
        });
        app.update();
        assert!(body(&mut app, PlayerId::LOCAL).0.translation.y >= height);
    }
    assert!(!stranded(&mut app));
    for &e in &ground {
        app.world_mut().entity_mut(e).remove::<ColliderDisabled>();
    }
    sink(&mut app, height);
    (0..5).for_each(|_| app.update());
    assert!((body(&mut app, PlayerId::LOCAL).0.translation.y - standing(height)).abs() < 0.1);
}
