//! The marker of a friend follows its robot as drawn this frame: seated in a moving hull, it is
//! carried by the pose of the hull of this frame, not by the stale `Transform` of the hull.

use bevy::ecs::system::RunSystemOnce;
use bevy::math::{DQuat, DVec3};
use bevy::prelude::*;

use super::friends::drawn;
use crate::space::Placed;

/// What a puppet hangs from, as the friend markers read it.
type Hangs<'w, 's> = Query<
    'w,
    's,
    (
        &'static Transform,
        Option<&'static ChildOf>,
        Option<&'static Placed>,
    ),
>;

/// A robot seated in a hull that flew 300 m since its `Transform` was written is found at its
/// seat on the hull as placed now, turned with the hull; a standing robot at its own pose.
#[test]
fn a_seated_friend_is_found_on_the_hull_of_this_frame() {
    let mut world = World::new();
    let hull = Placed {
        pos: DVec3::new(1000.0, 200.0, -300.0),
        rot: DQuat::from_rotation_y(std::f64::consts::FRAC_PI_2),
    };
    let seat = Vec3::new(0.0, 0.9, -1.3);
    let ship = world
        .spawn((hull, Transform::from_xyz(700.0, 200.0, -300.0)))
        .id();
    let chair = world
        .spawn((Transform::from_translation(seat), ChildOf(ship)))
        .id();
    let robot = world.spawn((Transform::IDENTITY, ChildOf(chair))).id();
    let standing = Placed {
        pos: DVec3::new(5.0, 1.0, 2.0),
        rot: DQuat::IDENTITY,
    };
    let walker = world.spawn((standing, Transform::IDENTITY)).id();
    let found =
        world.run_system_once(move |hangs: Hangs| (drawn(&hangs, robot), drawn(&hangs, walker)));
    let (sitting, walking) = found.expect("runs");
    let want = hull.pos + hull.rot * seat.as_dvec3();
    let sitting = sitting.expect("the seated robot is found");
    assert!(sitting.distance(want) < 1e-4, "{sitting} against {want}");
    assert_eq!(walking, Some(standing.pos));
}
