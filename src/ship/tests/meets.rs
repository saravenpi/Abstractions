//! Verifies what the hull of the ship meets: a boulder laid as an exact mesh and the body of an
//! animal stop it, and a mesh of the ground layer does not, as the hull reads the ground height
//! by itself, and an animal is never a floor the ship stands on.

use avian3d::prelude::*;
use bevy::ecs::system::RunSystemOnce;
use bevy::math::{DQuat, DVec3};
use bevy::prelude::*;

use crate::ship::hull_cast::{Built, Solids};
use crate::space::{Anchor, Frame};
use crate::universe::{PlanetSpec, Universe};
use crate::world::boulder;
use crate::world::{ANIMALS, GROUND};

/// Returns a physics app placed on the home planet of seed 7 with `solid` spawned 20 m ahead of a
/// ship 2 m over the frame origin, and the planet.
fn stage(solid: impl Bundle) -> (App, PlanetSpec) {
    let universe = Universe::new(7);
    let planet = universe.planet(universe.home());
    let anchor = Anchor {
        frame: Frame::Surface(planet.id),
        origin: DVec3::Y * planet.radius,
        rotation: DQuat::IDENTITY,
        flat: false,
    };
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, AssetPlugin::default(), TransformPlugin))
        .add_plugins(PhysicsPlugins::default())
        .insert_resource(Built(Some(anchor)));
    app.finish();
    app.cleanup();
    app.world_mut().spawn(solid);
    (0..3).for_each(|_| app.update());
    (app, planet)
}

/// Returns how far the hull of a ship 2 m over the origin goes 40 m ahead before it meets
/// something in `app`, if it does.
fn sweep(app: &mut App, planet: &PlanetSpec) -> Option<f64> {
    let (id, radius) = (planet.id, planet.radius);
    let cast = move |solids: Solids| {
        let start = DVec3::Y * (radius + 2.0);
        let motion = DVec3::NEG_Z * 40.0;
        solids.cast(Frame::Surface(id), (start, DQuat::IDENTITY), motion, false)
    };
    let hit = app.world_mut().run_system_once(cast).expect("cast ran");
    hit.map(|hit| hit.distance)
}

/// A boulder on the default layer, an exact triangle mesh, stops the hull before it.
#[test]
fn the_hull_meets_a_boulder_mesh() {
    let rock = (
        RigidBody::Static,
        boulder(1.5),
        Transform::from_xyz(0.0, 0.0, -20.0),
    );
    let (mut app, planet) = stage(rock);
    let met = sweep(&mut app, &planet).expect("the boulder stops the hull");
    assert!(met > 10.0 && met < 20.0, "met at {met}");
}

/// The kinematic body of an animal stops the hull, so a landing ship never sinks into one.
#[test]
fn the_hull_meets_an_animal() {
    let layers = CollisionLayers::new(ANIMALS, LayerMask::ALL);
    let body = (RigidBody::Kinematic, Collider::capsule(0.5, 1.0), layers);
    let (mut app, planet) = stage((body, Transform::from_xyz(0.0, 2.0, -20.0)));
    let met = sweep(&mut app, &planet).expect("the animal stops the hull");
    assert!(met > 10.0 && met < 20.0, "met at {met}");
}

/// An animal under a landed ship is no floor: the deck ray under the ship passes it.
#[test]
fn an_animal_is_no_floor() {
    let layers = CollisionLayers::new(ANIMALS, LayerMask::ALL);
    let body = (RigidBody::Kinematic, Collider::capsule(0.5, 1.0), layers);
    let (mut app, planet) = stage((body, Transform::from_xyz(0.0, 0.0, 0.0)));
    let (id, radius) = (planet.id, planet.radius);
    let top =
        move |solids: Solids| solids.top(Frame::Surface(id), DVec3::Y * (radius + 2.0), radius);
    let top = app.world_mut().run_system_once(top).expect("the ray ran");
    assert_eq!(top, f64::NEG_INFINITY);
}

/// A triangle mesh of the ground layer is left to the height of the ground the hull reads.
#[test]
fn the_hull_passes_the_ground_mesh() {
    let layers = CollisionLayers::new(GROUND, LayerMask::ALL);
    let ground = (RigidBody::Static, boulder(1.5), layers);
    let (mut app, planet) = stage((ground, Transform::from_xyz(0.0, 0.0, -20.0)));
    assert_eq!(sweep(&mut app, &planet), None);
}
