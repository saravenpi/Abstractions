//! Tests that newly spawned detail chunks start without shadows, and that a LOD swap remeshes them
//! in place without dither ghosts or a visibility range.

use avian3d::prelude::Collider;
use bevy::camera::visibility::VisibilityRange;
use bevy::light::{NotShadowCaster, NotShadowReceiver};
use bevy::prelude::*;
use bevy::tasks::AsyncComputeTaskPool;

use super::Chunks;
use super::detail::{Detail, Work, refine};
use super::dither::Shadowless;
use super::plan::Loaded;
use super::turf::Turf;
use crate::space::Anchor;
use crate::universe::Universe;
use crate::world::globe::{ChunkId, Face};
use crate::world::ground::GroundMaterial;
use crate::world::mesh::Lod;
use crate::world::props::{Cover, PropAssets, spawn_props};
use crate::world::rocks::{Stand, Taken};
use crate::world::scatter::Rig;
use crate::world::{Globe, Planet, SpawnPoint, Terrain, WorldReady};

/// Returns an app holding the world resources of a planet, the `refine` system, the terrain of the
/// planet and the material of its props.
fn remesh_app() -> (App, Terrain, Handle<GroundMaterial>) {
    let mut app = App::new();
    let mut materials = Assets::<GroundMaterial>::default();
    let mut images = Assets::<Image>::default();
    let props = PropAssets::new(&mut materials, &mut images);
    let mat = props.material.clone();
    let globe = std::sync::Arc::new(Globe::new(7, 6000.0, 9.81));
    let terrain = Terrain::on(globe.clone(), globe.face_chart(Face::PosY));
    let universe = Universe::new(7);
    let body = universe.home();
    let spawn = Vec3::ZERO;
    let anchor = Anchor::surface(body, &terrain, spawn);
    let planet = Planet {
        body,
        globe: globe.clone(),
        day_seconds: 1200.0,
    };
    app.add_plugins(MinimalPlugins)
        .insert_resource(props)
        .insert_resource(terrain.clone())
        .insert_resource(universe)
        .insert_resource(planet)
        .insert_resource(anchor)
        .insert_resource(SpawnPoint(spawn))
        .init_resource::<Assets<Mesh>>()
        .init_resource::<Chunks>()
        .init_resource::<WorldReady>()
        .add_systems(Update, refine);
    (app, terrain, mat)
}

/// Spawns a shadowless chunk with one shadowless prop under it, and updates the app once. Returns
/// the chunk and the prop.
fn spawn_shadowless_chunk(app: &mut App, mat: &Handle<GroundMaterial>) -> (Entity, Entity) {
    let cube = app
        .world_mut()
        .resource_mut::<Assets<Mesh>>()
        .add(Cuboid::default());
    let entity = app
        .world_mut()
        .spawn((
            Mesh3d(cube.clone()),
            NotShadowCaster,
            NotShadowReceiver,
            Shadowless,
        ))
        .id();
    let cover = Cover {
        props: Some(cube),
        grass: None,
    };
    let [prop_entity, _] = spawn_props(&mut app.world_mut().commands(), entity, mat, cover);
    let prop_entity = prop_entity.expect("props spawned");
    app.update();
    (entity, prop_entity)
}

/// Inserts a loaded chunk at `chunk_id` whose detail is about to be remeshed at near LOD.
fn insert_loaded(
    app: &mut App,
    chunk_id: ChunkId,
    terrain: Terrain,
    (entity, prop_entity): (Entity, Entity),
) {
    let mut detail = Detail::new((Lod::Mid, false), Turf::new(None, false), None);
    detail.begin(
        Work::Terrain(Lod::Near),
        (terrain, IVec2::ZERO, super::dig::ChunkMods::default()),
        AsyncComputeTaskPool::get(),
    );
    let loaded = Loaded {
        entity,
        props: Some(prop_entity),
        stones: None,
        heights: Collider::cuboid(1.0, 1.0, 1.0),
        bodies: None,
        stone_bodies: None,
        solid: false,
        shown: true,
        detail,
        stand: Stand::of(0, &[], &Rig::PLAIN, &Taken::default()),
        center: bevy::math::DVec3::Y * 6000.0,
        shadowless: true,
    };
    app.world_mut()
        .resource_mut::<Chunks>()
        .loaded
        .insert(chunk_id, loaded);
}

/// Updates the app until the chunk at `chunk_id` reaches near LOD, for at most 200 frames.
fn settle_near(app: &mut App, chunk_id: ChunkId) {
    for _ in 0..200 {
        app.update();
        if app.world().resource::<Chunks>().loaded[&chunk_id]
            .detail
            .lod
            == Lod::Near
        {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
}

/// Newly spawned detail chunks and props start shadowless until `horizon` approves shadows, and
/// LOD terrain swaps replace the mesh directly without spawning dither ghosts or `VisibilityRange`.
#[test]
fn detail_chunks_spawn_shadowless_and_remesh_without_ghosts() {
    let (mut app, terrain, mat) = remesh_app();
    let (entity, prop_entity) = spawn_shadowless_chunk(&mut app, &mat);
    for target in [entity, prop_entity] {
        assert!(app.world().entity(target).contains::<Shadowless>());
        assert!(app.world().entity(target).contains::<NotShadowCaster>());
        assert!(app.world().entity(target).contains::<NotShadowReceiver>());
    }
    let chunk_id = ChunkId {
        face: Face::PosY,
        level: 4,
        x: 0,
        y: 0,
    };
    insert_loaded(&mut app, chunk_id, terrain, (entity, prop_entity));
    settle_near(&mut app, chunk_id);
    let chunks = app.world().resource::<Chunks>();
    assert_eq!(chunks.loaded[&chunk_id].detail.lod, Lod::Near);
    assert!(chunks.fades.idle());
    assert!(!app.world().entity(entity).contains::<VisibilityRange>());
    assert_eq!(
        app.world()
            .entity(entity)
            .get::<Children>()
            .map(Children::len),
        Some(1)
    );
}
