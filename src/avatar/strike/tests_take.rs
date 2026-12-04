//! Tests of taking a thrown javelin again: walking over one leaves it on the ground, and the
//! right mouse button takes it only once the robot aims at it and the prompt named the take. The
//! old interact key F takes nothing.

use bevy::prelude::*;

use super::super::Avatar;
use super::flight::{Rest, Spear};
use super::held::Held;
use super::pull::pull;
use super::stage::spear;
use crate::player::{Aimable, Aimed, Interact, Interacting, Player, SECONDARY, Verb};
use crate::render::GameCamera;
use crate::sim::PlayerId;

/// Where the eyes of the robot are, in the world of the test.
const EYE: Vec3 = Vec3::new(0.0, 0.7, -0.16);

/// Returns an app with the take, the local robot standing at the origin with empty hands, its
/// camera at the eyes looking level ahead, and a javelin lying across its feet. Returns the app,
/// the body, the camera and the javelin.
fn stage() -> (App, Entity, Entity, Entity) {
    let mut app = App::new();
    app.add_plugins(Interacting)
        .init_resource::<ButtonInput<KeyCode>>()
        .init_resource::<ButtonInput<MouseButton>>()
        .add_systems(Update, pull);
    let world = app.world_mut();
    let player = world
        .spawn((Player, PlayerId::LOCAL, Transform::IDENTITY))
        .id();
    let body = world.spawn((Avatar, ChildOf(player))).id();
    let camera = world
        .spawn((GameCamera, GlobalTransform::from_translation(EYE)))
        .id();
    let lying = Transform::from_xyz(0.6, -0.86, 0.0)
        .with_rotation(Quat::from_rotation_arc(Vec3::Y, Vec3::X));
    let javelin = Spear {
        item: spear(),
        velocity: Vec3::ZERO,
        rest: Rest::Lying,
        thrower: player,
        body,
        was: lying.translation,
        lent: None,
    };
    let javelin = world.spawn((javelin, GlobalTransform::from(lying))).id();
    (app, body, camera, javelin)
}

/// Returns the action the prompt names this frame and what it names.
fn named(app: &App) -> Option<(Verb, &'static str)> {
    let chosen = app.world().resource::<Interact>().chosen();
    chosen.map(|offer| (offer.verb, offer.thing))
}

/// Standing over a lying javelin and looking ahead leaves it on the ground and offers nothing;
/// looking down at it, once the aim lands on it, the prompt names the take; F leaves it there, and
/// the right mouse button then puts it in the hands.
#[test]
fn a_javelin_is_taken_with_the_right_mouse_only() {
    let (mut app, body, camera, javelin) = stage();
    for _ in 0..3 {
        app.update();
    }
    let stays = app.world().get_entity(javelin).is_ok();
    assert!(stays && named(&app).is_none(), "walking over it took it");
    let down = Transform::from_translation(EYE).looking_at(Vec3::new(0.0, -0.86, 0.0), Vec3::Y);
    app.world_mut()
        .entity_mut(camera)
        .insert(GlobalTransform::from(down));
    app.update();
    assert!(named(&app).is_none(), "offered with no aim on it");
    app.world_mut().resource_mut::<Aimed>().entity = Some(javelin);
    app.update();
    app.update();
    assert_eq!(named(&app), Some((Verb::Take, "javelin")));
    assert!(app.world().get_entity(javelin).is_ok(), "looking took it");
    let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
    keys.press(KeyCode::KeyF);
    app.update();
    assert!(app.world().get_entity(javelin).is_ok(), "F took it");
    app.world_mut()
        .resource_mut::<ButtonInput<MouseButton>>()
        .press(SECONDARY);
    app.update();
    let taken = app.world().get_entity(javelin).is_err();
    assert!(
        taken && app.world().get::<Held>(body).is_some(),
        "the right mouse button did not take it"
    );
}

/// A thrown javelin is a thing to aim at for a take, by the box of its shaft: from its point at its
/// origin back along its length.
#[test]
fn a_thrown_javelin_is_a_thing_to_aim_at() {
    let (mut app, _, _, javelin) = stage();
    let world = app.world_mut();
    world.add_observer(super::pull::aimable);
    let thrown = world.get::<Spear>(javelin).expect("the javelin").clone();
    let again = world.spawn(thrown.clone()).id();
    world.flush();
    let aim = *world.get::<Aimable>(again).expect("registered");
    let length = thrown.item.build.grip + thrown.item.build.reach();
    let (centre, half) = aim.bounds.expect("the box of its shaft");
    assert_eq!(aim.verb, Verb::Take);
    assert!((centre.y + length / 2.0).abs() < 1e-5 && (half.y - length / 2.0).abs() < 1e-5);
}
