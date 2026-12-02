//! A rock laid as an exact mesh is a solid to an animal: a walker sent at a real boulder stops
//! against it and never walks through, while the mesh of the ground under it stays walkable.

use avian3d::prelude::*;
use bevy::math::{Vec2, Vec3};
use bevy::prelude::*;

use super::beast::Beast;
use super::tests_collide::{physics_app, spawn_walker};
use crate::space::Anchor;
use crate::world::boulder;

/// Local position of the centre of the boulder, in metres in the frame of the spot.
const ROCK: Vec3 = Vec3::new(-3.0, 0.0, -12.0);

/// A walker heading straight at a boulder twice its rest size at 6 m/s for a second never gets
/// past its near face, nor into its middle.
#[test]
fn a_walker_stops_against_a_boulder_mesh() {
    let (mut app, terrain, spot, life, idx) = physics_app();
    let base_y = spot.ground(&terrain, Vec2::ZERO);
    let anchor = *app.world().resource::<Anchor>();
    let rock = anchor.to_render(spot.planet(ROCK.with_y(base_y)));
    let rot = anchor.rotation_to_render(spot.rot);
    app.world_mut().spawn((
        RigidBody::Static,
        boulder(2.0),
        Transform::from_translation(rock).with_rotation(rot),
    ));
    (0..3).for_each(|_| app.update());
    let start = (ROCK + Vec3::Z * 5.0).with_y(base_y);
    let walker = spawn_walker(&mut app, spot, &life, idx, (start, Vec3::NEG_Z * 6.0));
    for frame in 0..60 {
        app.update();
        let at = app.world().get::<Beast>(walker).unwrap().motion.root.at;
        let gap = (at - ROCK).with_y(0.0).length();
        assert!(
            at.z > ROCK.z && gap > 0.8,
            "frame {frame}: walked into the rock at {at}"
        );
    }
}
