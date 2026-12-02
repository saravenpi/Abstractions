//! The near look of the plants: the big props of a chunk close to the focus trade their plain merged mesh
//! for a mesh of smooth wood and a mesh of leaves, each with its own material, and take the plain one back
//! when the focus goes. Far chunks cost what they did.
//!
//! The near meshes are built off the main thread from the props the stand of the chunk keeps. The wood goes
//! onto the props entity itself, so its collider, its fades and its shadows stay as they were; the leaves
//! are a child of it. When something else gives the props entity a new mesh, a felled tree or a taken rock,
//! the near look is dropped and built again from the props that are left.

use std::time::Duration;

use bevy::camera::primitives::Aabb;
use bevy::math::DVec3;
use bevy::prelude::*;
use bevy::tasks::{AsyncComputeTaskPool, Task};
use bevy::time::common_conditions::on_timer;

use super::Chunks;
use super::embed::Embedding;
use super::finery::{dress_props, match_leaves};
use super::plan::Loaded;
use super::scene::Scene;
use super::spawn::Spawner;
use crate::world::blades::BladeAssets;
use crate::world::globe::ChunkId;
use crate::world::ground::GroundMaterial;
use crate::world::mesh::leaf_coord;
use crate::world::propmesh::fine::{Near, near_props_on};
use crate::world::propmesh::grown::habit;
use crate::world::propmesh::tune::{NEAR_MOST, NEAR_PER_HEIGHT};
use crate::world::props::PropAssets;
use crate::world::rocks::Stand;
use crate::world::scatter::Rig;

/// Metres from the focus to the nearest edge of a chunk under which its plants wear their near look.
pub const FINE_NEAR: f64 = 40.0;

/// How many times the near distance a chunk must be away before it takes its plain mesh back.
pub const FINE_SLACK: f64 = 1.4;

/// Seconds between two looks at which chunks are near.
pub const SCAN: f32 = 0.5;

/// Most chunks that start building their near look in one scan.
const STARTS: usize = 2;

/// Marks the props of a chunk whose near look is being built.
#[derive(Component)]
pub struct Refining {
    /// The task that builds it.
    pub(super) task: Task<Near>,
    /// The plain mesh the props wore when it started.
    pub(super) plain: Handle<Mesh>,
}

/// Marks the props of a chunk that wear their near look.
#[derive(Component)]
pub struct Refined {
    /// The plain mesh they take back.
    pub(super) plain: Handle<Mesh>,
    /// The box of the plain mesh.
    pub(super) bounds: Option<Aabb>,
    /// The mesh of their wood, which the props entity draws.
    pub(super) wood: Handle<Mesh>,
    /// The child that draws their leaves, when they have any.
    pub(super) leaves: Option<Entity>,
}

/// Returns whether the plants of a chunk whose nearest edge is `metres` from the focus should change their
/// look: to the near one within the near distance, back to the plain one past that distance and the slack,
/// and nothing while `fine` already says what they should wear.
pub fn turns(metres: f64, fine: bool) -> Option<bool> {
    match fine {
        false if metres < FINE_NEAR => Some(true),
        true if metres > FINE_NEAR * FINE_SLACK => Some(false),
        _ => None,
    }
}

/// Returns the metres from the focus to the nearest edge of a chunk within which its plants wear their near
/// look, for the tallest tree of the chunk `tallest` metres high: [`FINE_NEAR`], or farther for a tall crown,
/// up to [`NEAR_MOST`].
pub fn near_reach(tallest: f32) -> f64 {
    (f64::from(tallest) * NEAR_PER_HEIGHT).clamp(FINE_NEAR, NEAR_MOST)
}

/// Returns the height in metres of the tallest tree that stands in `stand`.
fn tallest(stand: &Stand) -> f32 {
    let reference = habit(0).reference;
    stand
        .trees
        .iter()
        .map(|t| t.scale * reference)
        .fold(0.0, f32::max)
}

/// Starts the task that builds the near meshes of chunk `id` from the props its stand `l` keeps, the props
/// nearest the focus `at` first.
fn begin(spawner: &Spawner, id: ChunkId, l: &Loaded, at: DVec3) -> Task<Near> {
    let view = spawner.view(id);
    let coord = leaf_coord(&view, id);
    let props = l.stand.props().to_vec();
    AsyncComputeTaskPool::get().spawn(async move {
        let warp = Embedding::of(&view, coord);
        let (embed, turn) = (|p| warp.point(p), |p| warp.turn(p));
        let rig = Rig {
            embed: &embed,
            turn: &turn,
        };
        near_props_on(&props, &rig, warp.frame().local(at))
    })
}

/// Takes the near look off the props `entity`, or stops the building of one: its leaves go, it draws with
/// the `plain` material again, and it takes its plain mesh back when `restore` is set, which is not when
/// something already gave it a new one.
fn undress(
    commands: &mut Commands,
    entity: Entity,
    refined: Option<&Refined>,
    plain: &Handle<GroundMaterial>,
    restore: bool,
) {
    let mut props = commands.entity(entity);
    props.try_remove::<(Refining, Refined)>();
    let Some(refined) = refined else {
        return;
    };
    props.try_insert(MeshMaterial3d(plain.clone()));
    if restore {
        props.try_insert(Mesh3d(refined.plain.clone()));
    }
    if let Some(bounds) = refined.bounds {
        props.try_insert(bounds);
    }
    if let Some(leaves) = refined.leaves {
        commands.entity(leaves).try_despawn();
    }
}

/// Looks at every drawn chunk with big props and starts or drops its near look by its distance from the
/// focus against the near reach of its tallest tree, a few starts at a time.
pub fn refine_props(
    mut commands: Commands,
    chunks: Res<Chunks>,
    spawner: Spawner,
    scene: Scene,
    dressed: Query<(Option<&Refined>, Has<Refining>, &Mesh3d)>,
) {
    let Some(at) = scene.at() else {
        return;
    };
    let pad = 0.71 * f64::from(crate::world::CHUNK_SIZE);
    let mut starts = 0;
    for (id, l) in chunks.loaded.iter() {
        let Some((entity, Ok((refined, refining, mesh)))) = l.props.map(|e| (e, dressed.get(e)))
        else {
            continue;
        };
        let metres = (l.center.distance(at) - pad) * FINE_NEAR / near_reach(tallest(&l.stand));
        let wanted = turns(metres, refined.is_some() || refining);
        let ready = l.shown && starts < STARTS && !l.stand.props().is_empty();
        if wanted == Some(true) && ready {
            starts += 1;
            let (task, plain) = (begin(&spawner, *id, l, at), mesh.0.clone());
            commands.entity(entity).try_insert(Refining { task, plain });
        } else if wanted == Some(false) {
            undress(
                &mut commands,
                entity,
                refined,
                &spawner.assets.material,
                true,
            );
        }
    }
}

/// Drops the near look of props that something gave a new mesh, so the next scan builds it again from the
/// props that are left.
pub fn keep_props(
    mut commands: Commands,
    assets: Res<PropAssets>,
    dressed: Query<(Entity, &Refined, &Mesh3d)>,
) {
    for (entity, refined, mesh) in &dressed {
        if mesh.0 != refined.wood {
            undress(
                &mut commands,
                entity,
                Some(refined),
                &assets.material,
                false,
            );
        }
    }
}

/// Registers the near look of the plants: after the chunks are mended, the looks whose mesh was replaced
/// are dropped, the chunks are scanned twice a second, one built look is put on per frame, and the leaves
/// follow the fade and the shadow of their props.
pub fn near_looks(app: &mut App) {
    crate::world::propmesh::cover::plugin(app);
    let scan = on_timer(Duration::from_secs_f32(SCAN));
    app.add_systems(
        Update,
        (
            keep_props.run_if(any_with_component::<Refined>),
            refine_props.run_if(scan),
            dress_props
                .run_if(any_with_component::<Refining>.and_then(resource_exists::<BladeAssets>)),
            match_leaves.run_if(any_with_component::<Refined>),
        )
            .chain()
            .after(super::mend)
            .run_if(crate::world::streaming),
    );
}

#[cfg(test)]
#[path = "tests_fine.rs"]
mod tests;
