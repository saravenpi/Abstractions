//! Tests of the readiness of the world: a focus in the air gets ready on coarse ground alone,
//! and a focus on the ground still waits for the solid chunks under it.

use bevy::ecs::system::RunSystemOnce;
use bevy::math::DVec3;
use bevy::prelude::*;
use bevy::tasks::AsyncComputeTaskPool;

use super::near::Around;
use super::tests_stream::{go, idle, world};
use super::{Calm, Chunks, watch_calm};
use crate::space::Anchor;
use crate::world::digs::Digs;
use crate::world::vox::lit::{Job, Shown};
use crate::world::vox::{Lit, Op, RegionKey, Vox};
use crate::world::{Planet, SpawnPoint, Terrain, WorldReady};

/// Returns the planet position of the spawn point of `app`.
fn spawn(app: &App) -> DVec3 {
    let anchor = *app.world().resource::<Anchor>();
    anchor.to_frame(app.world().resource::<SpawnPoint>().0)
}

/// Returns true when the world of `world` is flagged ready.
fn ready(world: &World) -> bool {
    world.resource::<WorldReady>().0
}

/// A body that starts 6560 m up, as the owner's saved place was, gets ready: the quadtree
/// settles on coarse ground under it and no detail chunk is waited for. Before the fix the
/// loading screen stayed on "Generating" for ever here.
#[test]
fn a_focus_in_the_air_gets_ready() {
    let mut app = world();
    let ground = spawn(&app);
    let high = ground + ground.normalize() * 6560.0;
    go(&mut app, Some(high), "a place in the air", ready);
    let chunks = app.world().resource::<Chunks>();
    let terrain = app.world().resource::<Terrain>();
    let around = Around::new(terrain, high).expect("a face chart");
    assert!(chunks.grown.is_some());
    assert!(around.near.iter().all(|id| !chunks.loaded.contains_key(id)));
    assert!(chunks.tree.leaves().iter().all(|id| chunks.nodes.has(*id)));
}

/// A body that starts on the ground is ready only once the leaf under it and the leaves that
/// touch it are solid: the rule for the air never lets the game start over missing ground.
#[test]
fn a_focus_on_the_ground_waits_for_solid_chunks() {
    let mut app = world();
    let ground = spawn(&app);
    go(&mut app, None, "the spawn chunks", ready);
    let chunks = app.world().resource::<Chunks>();
    let terrain = app.world().resource::<Terrain>();
    let around = Around::new(terrain, ground).expect("a face chart");
    let solid = |id| chunks.loaded.get(id).is_some_and(|loaded| loaded.solid);
    assert!(around.near.iter().all(solid));
}

/// A focus a few hundred metres up, where only some of the leaves under it are still built,
/// gets ready too, and every leaf the quadtree holds under it is solid by then.
#[test]
fn a_focus_at_the_edge_of_the_detail_gets_ready() {
    for lift in [400.0, 2068.0] {
        let mut app = world();
        let ground = spawn(&app);
        let high = ground + ground.normalize() * lift;
        go(&mut app, Some(high), "a place low in the air", ready);
        let chunks = app.world().resource::<Chunks>();
        let held = |id: &&crate::world::globe::ChunkId| chunks.tree.leaves().contains(*id);
        let terrain = app.world().resource::<Terrain>();
        let around = Around::new(terrain, high).expect("a face chart");
        let solid = |id| chunks.loaded.get(id).is_some_and(|loaded| loaded.solid);
        assert!(around.near.iter().filter(held).all(solid), "{lift}");
    }
}

/// A body that starts in orbit, and one that starts just past where the planet stops being
/// drawn, which is where a seated player in open space or in a warp loads, both get ready.
#[test]
fn a_focus_in_orbit_and_beyond_gets_ready() {
    for share in [0.2, 0.505] {
        let mut app = world();
        let ground = spawn(&app);
        let radius = app.world().resource::<Terrain>().globe().radius();
        let lift = radius * share;
        let high = ground.normalize() * (radius + lift);
        go(&mut app, Some(high), "a place in space", ready);
        assert!(app.world().resource::<Chunks>().loaded.is_empty(), "{lift}");
    }
}

/// Returns the key of the region of the first loaded chunk, and a voxel sphere carved into it.
fn carved_region(app: &App) -> (RegionKey, Vox) {
    let leaf = *app
        .world()
        .resource::<Chunks>()
        .loaded
        .keys()
        .next()
        .unwrap();
    let body = app.world().resource::<Planet>().body;
    let globe = app.world().resource::<Terrain>().globe().clone();
    let key = RegionKey::of(leaf);
    let mut vox = Vox::default();
    let op = Op::Sphere {
        centre_q4: [256, 0, 256],
        r_q4: 16,
    };
    vox.carve(&globe, (body, key), op, &Digs::default())
        .unwrap();
    (key, vox)
}

/// `Calm` stays false while `Lit` has pending jobs or a loaded `Vox` region has no host entity,
/// and flips to true once `Lit` is idle and hosted.
#[test]
fn a_world_waits_for_voxel_work_and_hosts_before_calm() {
    let mut app = world();
    app.init_resource::<Calm>();
    go(&mut app, None, "the settled spawn chunks", idle);
    let (key, vox) = carved_region(&app);
    let check = |a: &mut App| {
        a.world_mut().run_system_once(watch_calm).unwrap();
        a.world().resource::<Calm>().0
    };
    app.insert_resource(vox).insert_resource(Lit::default());
    assert!(!check(&mut app));
    let mut lit = Lit::default();
    lit.shown.insert(
        key,
        Shown {
            host: Some(Entity::PLACEHOLDER),
            ..default()
        },
    );
    lit.jobs.push(Job::Mesh(
        key,
        0,
        AsyncComputeTaskPool::get().spawn(std::future::pending()),
    ));
    app.insert_resource(lit);
    assert!(!check(&mut app));
    app.world_mut().resource_mut::<Lit>().jobs.clear();
    assert!(check(&mut app));
}
