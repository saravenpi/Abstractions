//! Tests of the room ahead of the robot: a thing put down in front of a wall lies short of it by
//! its own half width, never inside it, and goes its full way where nothing stands.

use avian3d::prelude::*;
use bevy::ecs::system::RunSystemOnce;
use bevy::prelude::*;

use super::wall::room;

/// Returns a physics app with a static wall 0.4 m thick whose near face stands `face` metres
/// ahead of the origin along -Z.
fn stage(face: f32) -> App {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, AssetPlugin::default(), TransformPlugin))
        .add_plugins(PhysicsPlugins::default());
    app.finish();
    app.cleanup();
    let wall = Transform::from_xyz(0.0, 0.0, -(face + 0.2));
    app.world_mut()
        .spawn((RigidBody::Static, Collider::cuboid(4.0, 4.0, 0.4), wall));
    (0..3).for_each(|_| app.update());
    app
}

/// Returns the room ahead along -Z from the origin for a thing `half` metres across, up to
/// `far`, with `wall_open` telling whether the ray meets walls.
fn ahead(app: &mut App, (far, half): (f32, f32), wall_open: bool) -> f32 {
    let ask = move |space: SpatialQuery| {
        let open = move |_: Entity| wall_open;
        room(&space, (Vec3::ZERO, Dir3::NEG_Z), (far, half), &open)
    };
    app.world_mut().run_system_once(ask).expect("the ray ran")
}

/// A thing 0.4 m across dropped toward a wall 1 m ahead lies with its far edge at the wall.
#[test]
fn a_thing_stops_short_of_a_wall() {
    let mut app = stage(1.0);
    let went = ahead(&mut app, (1.7, 0.2), true);
    assert!((went - 0.8).abs() < 0.01, "went {went} m");
}

/// A wall right against the robot leaves the thing at its feet, not behind it.
#[test]
fn a_wall_at_the_feet_keeps_the_thing_there() {
    let mut app = stage(0.1);
    let went = ahead(&mut app, (1.7, 0.2), true);
    assert!(went.abs() < 1e-3, "went {went} m");
}

/// With nothing in the way, or a wall the ray leaves out, the thing goes its full way.
#[test]
fn an_open_way_is_gone_in_full() {
    let mut far = stage(5.0);
    assert!((ahead(&mut far, (1.7, 0.2), true) - 1.7).abs() < 1e-3);
    let mut skipped = stage(1.0);
    assert!((ahead(&mut skipped, (1.7, 0.2), false) - 1.7).abs() < 1e-3);
}
