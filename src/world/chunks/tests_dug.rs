//! Tests of dug chunks: the ground a body stands on is the ground drawn, also when a dig lands while
//! the chunk rebuilds its terrain at another level.

use avian3d::prelude::*;
use bevy::ecs::system::RunSystemOnce;
use bevy::math::DVec3;
use bevy::mesh::{Indices, VertexAttributeValues};
use bevy::prelude::*;
use bevy::tasks::AsyncComputeTaskPool;

use super::Chunks;
use super::detail::Work;
use super::dig::{remesh_dug_chunk, spawner_mods};
use super::spawn::Spawner;
use super::tests_stream::{go, settle_at_spawn, world};
use crate::universe::BodyId;
use crate::world::Terrain;
use crate::world::digs::{DigStamp, Digs};
use crate::world::globe::ChunkId;
use crate::world::mesh::{Lod, leaf_coord};

/// Metres the feet may stand off the drawn ground.
const TOLERANCE: f32 = 0.01;

/// The chunk the test digs into.
#[derive(Resource, Clone, Copy)]
struct Target(ChunkId);

/// Sends the target chunk back to the middle level and starts its rebuild at the finest one from the
/// ground as it is now, undug. Returns the planet it is on and the direction of its middle.
fn rebuild_undug(
    target: Res<Target>,
    mut chunks: ResMut<Chunks>,
    spawner: Spawner,
) -> (BodyId, DVec3) {
    let view = spawner.view(target.0);
    let coord = leaf_coord(&view, target.0);
    let mods = spawner_mods(&spawner);
    let planet = mods.planet;
    let l = chunks
        .loaded
        .get_mut(&target.0)
        .expect("the chunk is loaded");
    l.detail.lod = Lod::Mid;
    let work = Work::Terrain(Lod::Near);
    l.detail
        .begin(work, (view, coord, mods), AsyncComputeTaskPool::get());
    (planet, l.center.normalize())
}

/// Mends the target chunk for the digs of now, as `mend_digs` does when a crater lands.
fn mend(
    target: Res<Target>,
    mut commands: Commands,
    mut chunks: ResMut<Chunks>,
    mut spawner: Spawner,
) {
    let view = spawner.view(target.0);
    let coord = leaf_coord(&view, target.0);
    let mods = spawner_mods(&spawner);
    let l = chunks
        .loaded
        .get_mut(&target.0)
        .expect("the chunk is loaded");
    remesh_dug_chunk(&mut commands, &mut spawner, l, (&view, coord, &mods));
}

/// Returns the surface of the triangles of `mesh`, as a collider a ray can be cast against, and the
/// lowest and the highest height of its vertices in the frame of its chunk.
fn surface(mesh: &Mesh) -> (Collider, (f32, f32)) {
    let Some(VertexAttributeValues::Float32x3(at)) = mesh.attribute(Mesh::ATTRIBUTE_POSITION)
    else {
        panic!("the mesh has positions");
    };
    let Some(Indices::U32(indices)) = mesh.indices() else {
        panic!("the mesh has u32 indices");
    };
    let at: Vec<Vec3> = at.iter().map(|p| Vec3::from_array(*p)).collect();
    let low = at.iter().map(|p| p.y).fold(f32::INFINITY, f32::min);
    let high = at.iter().map(|p| p.y).fold(f32::NEG_INFINITY, f32::max);
    let tris = indices.as_chunks::<3>().0.to_vec();
    (Collider::trimesh(at, tris), (low, high))
}

/// Returns the metres a ray falls to `ground` from 10 m over the highest height `span` gives, at
/// point `(x, z)` of the frame of a chunk, reaching 10 m under its lowest. The frame of a chunk is
/// rooted at sea level, so its ground may lie hundreds of metres over the origin.
fn fall(ground: &Collider, (x, z): (f32, f32), (low, high): (f32, f32)) -> Option<f32> {
    let from = Vec3::new(x, high + 10.0, z);
    let reach = high - low + 20.0;
    let hit = ground.cast_ray(Vec3::ZERO, Quat::IDENTITY, from, Vec3::NEG_Y, reach, true);
    hit.map(|(distance, _)| distance)
}

/// Settles a world, starts a rebuild of one of its finest chunks from the undug ground, then digs a
/// crater in its middle and mends it, as a dig landing during the rebuild does. Returns the chunk and
/// the metres the crater took out at its middle.
fn dig_during_rebuild(app: &mut App) -> (ChunkId, f32) {
    settle_at_spawn(app);
    let chunks = app.world().resource::<Chunks>();
    let id = chunks
        .loaded
        .iter()
        .find(|(_, l)| l.detail.lod == Lod::Near && l.shown && !l.detail.busy())
        .map(|(id, _)| *id)
        .expect("a settled chunk on the finest grid");
    app.world_mut().insert_resource(Target(id));
    let aimed = app.world_mut().run_system_once(rebuild_undug);
    let (planet, middle) = aimed.expect("the rebuild starts");
    let mut digs = Digs::default();
    digs.push(DigStamp {
        planet,
        dir: middle.to_array(),
        radius: 12.0,
        depth: 2.0,
    });
    let radius = app.world().resource::<Terrain>().globe().radius();
    let taken = digs.depth_at(planet, middle, radius);
    app.world_mut().insert_resource(digs);
    app.world_mut()
        .run_system_once(mend)
        .expect("the chunk is mended");
    (id, taken)
}

/// Asserts that at points across chunk `id` of `world` the collider the feet stand on and the triangles
/// drawn lie within [`TOLERANCE`] of each other, or both leave a hole, such as a cave mouth, and that
/// most points meet ground.
fn assert_feet_on_drawn(world: &World, id: ChunkId) {
    let l = &world.resource::<Chunks>().loaded[&id];
    let handle = world
        .get::<Mesh3d>(l.entity)
        .expect("the chunk is drawn")
        .0
        .clone();
    let meshes = world.resource::<Assets<Mesh>>();
    let (drawn, span) = surface(meshes.get(&handle).expect("the drawn mesh"));
    let mut met = 0;
    for (k, m) in (-6..=6).flat_map(|k| (-6..=6).map(move |m| (k, m))) {
        let at = (k as f32 * 3.7 + 0.3, m as f32 * 3.7 - 0.2);
        let (feet, seen) = (fall(&l.heights, at, span), fall(&drawn, at, span));
        met += usize::from(feet.is_some() && seen.is_some());
        let gap = match (feet, seen) {
            (Some(feet), Some(seen)) => (feet - seen).abs(),
            (None, None) => 0.0,
            _ => f32::INFINITY,
        };
        assert!(
            gap < TOLERANCE,
            "at {at:?}: feet {feet:?} m down, drawn ground {seen:?} m down"
        );
    }
    assert!(met >= 100, "only {met} of 169 points met the ground");
}

/// A crater dug into a chunk while it rebuilds at the finest level is drawn once the rebuild lands:
/// the rebuild started from the undug ground is dropped and starts again from the dug ground, so the
/// feet stand on the ground drawn, within [`TOLERANCE`], over the whole chunk.
#[test]
fn a_dig_during_a_level_rebuild_is_drawn_where_the_feet_stand() {
    let mut app = world();
    let (id, taken) = dig_during_rebuild(&mut app);
    assert!(taken > 0.5, "the crater took {taken} m out of the middle");
    go(&mut app, None, "the rebuild to land", |w| {
        let l = &w.resource::<Chunks>().loaded[&id];
        l.detail.lod == Lod::Near && !l.detail.busy()
    });
    assert_feet_on_drawn(app.world(), id);
}
