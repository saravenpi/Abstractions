//! A headless run of the habitat in the spawned base: its rooms are drawn only from near, its door
//! opens and shuts, it is aimed at by its doorway and its leaf, and a world that ends leaves the door
//! shut.

use avian3d::prelude::*;
use bevy::camera::primitives::Aabb;
use bevy::ecs::system::RunSystemOnce;
use bevy::prelude::*;

use super::door::{Barrier, Leaf, OPENING};
use super::spawn::{Home, Inside};
use super::tests_app::{count, focus, wait, world};
use super::{Base, Door, Fixture};

/// Returns an app whose base is found and spawned, with the focus three metres from its centre.
fn spawned() -> App {
    let mut app = world();
    wait(&mut app, "the base to be found", |w| {
        w.contains_resource::<Base>()
    });
    focus(&mut app, 3.0);
    wait(&mut app, "the base to spawn", |w| count::<Home>(w) == 1);
    (0..5).for_each(|_| app.update());
    app
}

/// Returns whether the furniture and the lights of the rooms are drawn.
fn rooms_shown(world: &mut World) -> Visibility {
    let mut rooms = world.query_filtered::<&Visibility, With<Inside>>();
    *rooms.single(world).expect("one inside")
}

/// Returns true when the box that closes the doorway is out of the way.
fn doorway_free(world: &mut World) -> bool {
    let mut barriers = world.query_filtered::<Has<ColliderDisabled>, With<Barrier>>();
    barriers.single(world).expect("one barrier")
}

/// Returns where the leaf of the door is, in the frame of the doorway.
fn leaf(world: &mut World) -> Vec3 {
    let mut leaves = world.query_filtered::<&Transform, With<Leaf>>();
    leaves.single(world).expect("one leaf").translation
}

/// The furniture and the lights of the rooms are drawn near the door, hidden 200 m away, still hidden
/// on the way back 82 m from the door, inside the band between the two distances, drawn again at 30 m
/// and still drawn on the way out through the band.
#[test]
fn the_rooms_are_drawn_only_from_near() {
    let mut app = spawned();
    assert_eq!(rooms_shown(app.world_mut()), Visibility::Inherited);
    for (away, shown) in [
        (200.0, Visibility::Hidden),
        (70.0, Visibility::Hidden),
        (30.0, Visibility::Inherited),
        (70.0, Visibility::Inherited),
    ] {
        focus(&mut app, away);
        assert_eq!(rooms_shown(app.world_mut()), shown, "{away} m away");
    }
}

/// The door opens and shuts: the leaf slides more than 1.2 m and the doorway is free, then the leaf is
/// back and the doorway closed. A body in the doorway of a shut door does not open it. A world that
/// ends leaves the door shut for the next one.
#[test]
fn the_door_opens_shuts_and_is_shut_by_a_new_world() {
    let mut app = spawned();
    let shut = leaf(app.world_mut());
    assert!(!doorway_free(app.world_mut()));
    app.world_mut().resource_mut::<Door>().open = true;
    wait(&mut app, "the door to open", |w| {
        w.resource::<Door>().phase == 1.0
    });
    app.update();
    let slid = leaf(app.world_mut()).distance(shut);
    assert!(slid > 1.2 && doorway_free(app.world_mut()), "slid {slid}");
    app.world_mut().resource_mut::<Door>().open = false;
    wait(&mut app, "the door to shut", |w| {
        w.resource::<Door>().phase == 0.0
    });
    app.update();
    assert!(!doorway_free(app.world_mut()));
    assert!(leaf(app.world_mut()).distance(shut) < 1e-4);
    app.world_mut().resource_mut::<Door>().held = true;
    (0..60).for_each(|_| app.update());
    assert!(!doorway_free(app.world_mut()));
    assert_eq!(app.world().resource::<Door>().phase, 0.0);
    let forget = super::forget;
    let ran = app.world_mut().run_system_once(forget);
    ran.expect("the world ends");
    assert_eq!(*app.world().resource::<Door>(), Door::default());
}

/// The door is aimed at by its doorway, which stays where the shut leaf is and spans the hole
/// through the front wall, and by its leaf, which slides under the doorway.
#[test]
fn the_door_is_aimed_at_by_its_doorway_and_its_leaf() {
    let mut app = spawned();
    let world = app.world_mut();
    let mut doorways = world.query_filtered::<(Entity, &Fixture, &Aabb), Without<Leaf>>();
    let found: Vec<(Entity, Aabb)> = doorways
        .iter(world)
        .filter(|(_, fixture, _)| **fixture == Fixture::Door)
        .map(|(doorway, _, aabb)| (doorway, *aabb))
        .collect();
    assert_eq!(found.len(), 1, "one doorway");
    let (doorway, aabb) = found[0];
    assert_eq!(aabb, OPENING);
    let mut leaves = world.query_filtered::<(&Fixture, &ChildOf), With<Leaf>>();
    let (fixture, of) = leaves.single(world).expect("one leaf");
    assert_eq!((*fixture, of.parent()), (Fixture::Door, doorway));
}
