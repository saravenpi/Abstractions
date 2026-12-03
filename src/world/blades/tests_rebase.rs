//! Test of the bands of blades across a rebase: a rebase of the anchor keeps every band where it stands.

use std::sync::Arc;

use bevy::ecs::system::RunSystemOnce;
use bevy::prelude::*;

use super::tiles::{Eye, Meadow, Tile, seen};
use super::tune::Density;
use crate::render::GameCamera;
use crate::settings::GrassDensity;
use crate::space::{Anchor, Shift, rebased};
use crate::universe::Universe;
use crate::world::Terrain;
use crate::world::globe::{Face, Globe};

/// The density of the densest step of the setting, which builds the most bands.
const HIGH: Density = Density::of(GrassDensity::High);

/// Returns a world on a planet of 30 km whose anchor stands at chart position (40, -25), with a player body far
/// enough from it for a rebase and the game camera at its eyes, their global transforms those of the last frame,
/// and the body and the camera.
fn scene() -> (World, Entity, Entity) {
    let globe = Arc::new(Globe::new(4, 30_000.0, 9.81));
    let terrain = Terrain::on(globe.clone(), globe.face_chart(Face::PosX)).around(40.0, -25.0);
    let anchor = Anchor::surface(
        Universe::new(4).home(),
        &terrain,
        Vec3::new(40.0, 2.0, -25.0),
    );
    let mut world = World::new();
    world.insert_resource(terrain);
    world.insert_resource(anchor);
    let body = Transform::from_xyz(420.0, 3.0, -60.0);
    let eyes = Transform::from_xyz(0.0, 1.6, 0.0);
    let parent = world.spawn((body, GlobalTransform::from(body))).id();
    let camera = (
        GameCamera,
        eyes,
        GlobalTransform::from(body * eyes),
        ChildOf(parent),
    );
    let camera = world.spawn(camera).id();
    (world, parent, camera)
}

/// Returns where `tend` sees the camera of `world`.
fn eye_of(world: &mut World) -> Vec3 {
    let look = |t: Res<Terrain>,
                a: Res<Anchor>,
                h: TransformHelper,
                c: Query<Entity, With<GameCamera>>| {
        seen(&t, &a, &h, c.single().expect("a camera"))
    };
    world
        .run_system_once(look)
        .expect("runs")
        .expect("a camera pose")
}

/// Holds in `meadow` every band a camera at `at` wants, each with an entity of `world`.
fn fill(meadow: &mut Meadow, world: &mut World, at: Vec3) {
    let (mut wanted, mut gone) = (Vec::new(), Vec::new());
    meadow.plan(Eye::new(at.xz(), 1.7, HIGH), &mut wanted, &mut gone);
    for (_, spot) in wanted {
        let tile = Tile {
            entity: Some(world.spawn_empty().id()),
            stale: false,
        };
        meadow.tiles.insert(spot, tile);
    }
}

/// Rebases the anchor of `world` under `body` as the frame systems do in `FixedFirst`: the anchor and the
/// transform of the body change, the global transforms stay those of the frame before. Returns where the global
/// transform of `camera` would put it under the new anchor.
fn rebase(world: &mut World, (body, camera): (Entity, Entity)) -> Vec3 {
    let old = *world.resource::<Anchor>();
    let radius = world.resource::<Terrain>().globe().radius();
    let pose = *world.get::<Transform>(body).expect("a body");
    let next = rebased(&old, radius, pose.translation).expect("far enough for a rebase");
    let shift = Shift::between(&old, &next);
    let moved = Transform {
        translation: shift.point(pose.translation),
        rotation: shift.turn(pose.rotation),
        ..pose
    };
    world.entity_mut(body).insert(moved);
    world.insert_resource(next);
    let last = world.get::<GlobalTransform>(camera).expect("a pose");
    world
        .resource::<Terrain>()
        .locate(next.to_frame(last.translation()))
}

/// On the frame of a rebase, before the transforms are propagated, the camera is seen where it stands, so the
/// meadow drops and wants no band; the global transform of the last frame would put it hundreds of metres off.
#[test]
fn a_rebase_keeps_the_bands() {
    let (mut world, body, camera) = scene();
    let before = eye_of(&mut world);
    let mut meadow = Meadow::default();
    fill(&mut meadow, &mut world, before);
    let held = meadow.tiles.len();
    let stale = rebase(&mut world, (body, camera));
    let after = eye_of(&mut world);
    assert!(
        after.distance(before) < 0.01,
        "moved {} m",
        after.distance(before)
    );
    assert!(
        stale.distance(before) > 100.0,
        "the old pose is only {} m off",
        stale.distance(before)
    );
    let (mut wanted, mut gone) = (Vec::new(), Vec::new());
    meadow.plan(Eye::new(after.xz(), 1.7, HIGH), &mut wanted, &mut gone);
    assert!(
        gone.is_empty() && wanted.is_empty(),
        "{} dropped, {} wanted",
        gone.len(),
        wanted.len()
    );
    assert_eq!(meadow.tiles.len(), held);
}
