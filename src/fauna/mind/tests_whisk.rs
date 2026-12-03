//! Tests of the whiskers against a real collider: they cast the ball the collisions sweep, so a crate
//! lower than the chest of an animal, which stops its body, is felt before the animal walks into it.

use std::time::Duration;

use avian3d::prelude::*;
use bevy::ecs::system::RunSystemOnce;
use bevy::prelude::*;
use bevy::time::TimeUpdateStrategy;

use super::whisk::free;

/// Radius in metres of the ball of the animal of these tests and the height of its middle over its root:
/// an animal 1.5 m high at the hip.
const BALL: (f32, f32) = (0.6, 0.75);

/// Returns a headless physics app holding a crate 0.6 m wide and 0.4 m high, 3 m along +X from the root
/// of the animal, with the collider trees built.
fn yard() -> App {
    let frame = TimeUpdateStrategy::ManualDuration(Duration::from_secs_f64(1.0 / 30.0));
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, AssetPlugin::default(), TransformPlugin))
        .add_plugins(PhysicsPlugins::default())
        .init_asset::<Mesh>()
        .insert_resource(frame);
    app.finish();
    app.cleanup();
    let body = (RigidBody::Static, Collider::cuboid(0.6, 0.4, 0.6));
    app.world_mut()
        .spawn((body, Transform::from_xyz(3.0, 0.2, 0.0)));
    (0..3).for_each(|_| app.update());
    app
}

/// Returns the free metres the ball of [`BALL`] feels from the root of the animal along `way` in `app`.
fn felt(app: &mut App, way: Dir3) -> Option<f32> {
    let (radius, lift) = BALL;
    let cast = move |query: SpatialQuery| {
        let shape = Collider::sphere(radius);
        free(
            &query,
            (&shape, radius),
            (Vec3::Y * lift, way, 6.0),
            &|_| true,
        )
    };
    app.world_mut()
        .run_system_once(cast)
        .expect("the cast runs")
}

/// A crate whose top is under the middle of the ball, but over its bottom, is felt along +X within 3 m,
/// and nothing is felt along -X. A ray from the middle of the ball, the whisker of old, passes over it.
#[test]
fn the_whiskers_feel_a_crate_under_the_chest() {
    let mut app = yard();
    let ahead = felt(&mut app, Dir3::X);
    assert!(ahead.is_some_and(|m| m < 3.0), "ahead it felt {ahead:?}");
    assert_eq!(felt(&mut app, Dir3::NEG_X), None);
}
