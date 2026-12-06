//! Pipeline warm-up: while the boot screen covers the loaded world, every material and mesh layout
//! in the world is drawn once, tiny, in front of the camera, so that no shader pipeline compiles
//! the first time something appears in play.
//!
//! Each material is drawn twice: once whole and once halfway through a dithered fade, because
//! a fading mesh (see `world::chunks::dither`) selects another pipeline variant.
//!
//! A camera high above the ground carries no ambient occlusion and no prepass, and one near water or
//! inside the sheath of an entry the prepasses alone (see [`super::shade`]): each set selects another
//! variant of every pipeline. So the copies and the world stay on screen three times as long, and
//! the camera draws each later third with one of the sets it does not have where it stands: see
//! [`Warmed::passes`]. On macOS a pipeline compiles on the frame that first draws it, so one left
//! out here freezes the game the first time the player climbs or dives.
//!
//! Materials of type `StandardMaterial` are covered here. A module with its own material type
//! calls [`warm_material`] once; meshes that only appear later go into [`Warm::add`]. A skinned
//! mesh selects its own pipeline, and no animal may be near at the warm-up, so each material an
//! animal hide is drawn with is registered with [`warm_skinned`] and drawn on a skinned speck.

use std::collections::HashSet;

use bevy::asset::UntypedAssetId;
use bevy::camera::primitives::{Aabb, MeshAabb};
use bevy::camera::visibility::{NoFrustumCulling, VisibilityRange};
use bevy::light::NotShadowCaster;
use bevy::mesh::MeshVertexAttributeId;
use bevy::mesh::skinning::{SkinnedMesh, SkinnedMeshInverseBindposes};
use bevy::prelude::*;

use self::sets::SETS;
use super::GameCamera;
use crate::screens::WarmUp;

#[path = "warm_skin.rs"]
mod skin;

pub use skin::warm_skinned;

/// Size in metres of the largest side of a warm-up copy.
const SPECK: f32 = 0.01;

/// Distance in front of the camera of the warm-up copies, in metres.
const AHEAD: f32 = 1.5;

/// A visibility range whose fade spans the place of the copies, so the dithered variant of each
/// pipeline is drawn. A mesh that fades in play is added with it too.
pub const HALFWAY: VisibilityRange = VisibilityRange {
    start_margin: 0.0..AHEAD * 2.0,
    end_margin: f32::MAX..f32::MAX,
    use_aabb: false,
};

/// Frames the copies stay on screen with each set of camera passes: pipelines compile on other
/// threads over several frames.
pub const WARM_FRAMES: u32 = 30;

/// Spawns a tiny instance of one material and mesh on the entity it is given.
type Spawner = Box<dyn Fn(&mut EntityCommands) + Send + Sync>;

/// Materials and meshes to draw during the warm-up although nothing in the world shows them yet,
/// such as effects spawned on demand. Any module adds its own with [`Warm::add`].
#[derive(Resource, Default)]
pub struct Warm {
    extra: Vec<Spawner>,
    skinned: Vec<Spawner>,
}

impl Warm {
    /// Draws `mesh` with `material` during every warm-up.
    pub fn add<M: Material>(&mut self, mesh: Handle<Mesh>, material: Handle<M>) {
        self.extra.push(Box::new(move |entity| {
            entity.insert((Mesh3d(mesh.clone()), MeshMaterial3d(material.clone())));
        }));
    }

    /// Draws `mesh` with `material` and the components `with` during every warm-up: what else
    /// selects its pipeline or what its shader reads, such as the range of a dithered fade or the tag
    /// of a terrain mesh that morphs.
    pub fn add_with<M: Material, B: Bundle + Clone>(
        &mut self,
        mesh: Handle<Mesh>,
        material: Handle<M>,
        with: B,
    ) {
        self.extra.push(Box::new(move |entity| {
            let drawn = (Mesh3d(mesh.clone()), MeshMaterial3d(material.clone()));
            entity.insert((drawn, with.clone()));
        }));
    }
}

/// How far the warm-up has gone.
#[derive(Resource, Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Warmed {
    /// Copies drawn in this warm-up.
    pub copies: usize,
    /// Frames the copies have been on screen.
    pub frames: u32,
    /// True while the camera draws with another set of passes than its own, see [`Self::passes`].
    /// It lasts from the second [`WARM_FRAMES`] frames to the end.
    pub other: bool,
    /// Which [`WARM_FRAMES`] frames the warm-up is in, from 0 to one less than the [`SETS`].
    pub phase: u32,
    /// True once the copies stayed [`WARM_FRAMES`] frames with each set of passes.
    pub done: bool,
}

/// Marks the root of the warm-up copies.
#[derive(Component)]
struct Speck;

/// Ordering of the warm-up systems that run when the boot screen appears.
#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
struct Copies;

/// The material and the vertex layout of a mesh entity: what selects its pipeline. A mesh whose
/// data went to the render world has no readable layout and counts once per material.
type Key = (UntypedAssetId, Option<Vec<MeshVertexAttributeId>>);

/// The mesh, the material and the bounds of an entity drawn with a material of type `M`.
type Drawn<M> = (
    &'static Mesh3d,
    &'static MeshMaterial3d<M>,
    Option<&'static Aabb>,
);

/// Copies every mesh entity drawn with a material of type `M` whose pipeline key is new, under
/// the warm-up root, brought down to [`SPECK`]. Add it with [`warm_material`].
///
/// An entity drawn without frustum culling has no bounds of its own, so they come from the
/// vertices of its mesh: a sea sheet kilometres wide must shrink as much as any other copy.
///
/// A skinned mesh or any mesh with joint indices is left out: Bevy picks the skinned pipeline from
/// the vertex layout but the bind group from a live skin, so a copy without joints draws it with
/// the bind group of a plain mesh, which wgpu refuses. The specks of [`warm_skinned`] warm them.
fn copy<M: Material>(
    mut commands: Commands,
    root: Single<Entity, With<Speck>>,
    meshes: Res<Assets<Mesh>>,
    drawn: Query<Drawn<M>, Without<SkinnedMesh>>,
    mut warmed: ResMut<Warmed>,
) {
    let layout = |mesh: &Handle<Mesh>| {
        let attributes = meshes.get(mesh).and_then(|m| m.try_attributes().ok());
        attributes.map(|all| all.map(|(a, _)| a.id).collect())
    };
    let joints = Mesh::ATTRIBUTE_JOINT_INDEX.id;
    let mut seen: HashSet<Key> = HashSet::new();
    for (mesh, material, aabb) in &drawn {
        let key = (material.0.id().untyped(), layout(&mesh.0));
        let jointed = key.1.as_ref().is_some_and(|ids| ids.contains(&joints));
        if !jointed && seen.insert(key) {
            let own = || meshes.get(&mesh.0).and_then(MeshAabb::get_aabb);
            let size = aabb
                .copied()
                .or_else(own)
                .map_or(1.0, |b| b.half_extents.max_element() * 2.0);
            let scale = Transform::from_scale(Vec3::splat(SPECK / size.max(1.0e-4)));
            let copy = (mesh.clone(), material.clone(), scale, NoFrustumCulling);
            commands.spawn((copy.clone(), ChildOf(*root)));
            commands.spawn((copy, HALFWAY, ChildOf(*root)));
        }
    }
    warmed.copies += seen.len();
}

/// Makes the warm-up draw every material of type `M` found in the world when the boot screen
/// appears. Call it once per material type, from the plugin that owns the type.
pub fn warm_material<M: Material>(app: &mut App) {
    app.add_systems(OnEnter(WarmUp::Hidden), copy::<M>.in_set(Copies));
}

/// Spawns the root of the copies in front of the camera, with every registered extra, every
/// skinned speck and one shadowed light.
fn begin(
    mut commands: Commands,
    camera: Single<Entity, With<GameCamera>>,
    warm: Res<Warm>,
    mut binds: Option<ResMut<Assets<SkinnedMeshInverseBindposes>>>,
) {
    let pose = Transform::from_xyz(0.0, 0.0, -AHEAD);
    let root = commands
        .spawn((Speck, pose, Visibility::default(), ChildOf(*camera)))
        .id();
    for extra in &warm.extra {
        let speck = Transform::from_scale(Vec3::splat(SPECK));
        extra(&mut commands.spawn((speck, NoFrustumCulling, ChildOf(root))));
    }
    let skinned = skin::spawn(&mut commands, root, &warm.skinned, binds.as_deref_mut());
    let light = PointLight {
        intensity: 1.0,
        range: 0.05,
        shadow_maps_enabled: true,
        ..default()
    };
    commands.spawn((light, NotShadowCaster, ChildOf(root)));
    commands.insert_resource(Warmed {
        copies: warm.extra.len() + skinned,
        ..default()
    });
}

/// Counts the frames the copies have been drawn, turns the camera to another set of passes for
/// each later phase, and takes the copies away once every pipeline has had its frames with every
/// set, before the boot screen fades out over the world.
fn count(mut commands: Commands, mut warmed: ResMut<Warmed>, specks: Query<Entity, With<Speck>>) {
    let phases = SETS.len() as u32;
    warmed.frames += 1;
    let phase = warmed.frames / WARM_FRAMES;
    warmed.phase = phase.min(phases - 1);
    warmed.other = !warmed.done && phase >= 1;
    if warmed.other && phase >= phases {
        warmed.other = false;
        warmed.phase = 0;
        warmed.done = true;
        info!("warm-up drew {} materials and mesh layouts", warmed.copies);
        specks
            .iter()
            .for_each(|speck| commands.entity(speck).despawn());
    }
}

/// Takes the copies away once the boot screen lifts, and ends a warm-up that was cut short, so
/// the camera goes back to the passes of where it stands.
fn clear(mut commands: Commands, mut warmed: ResMut<Warmed>, specks: Query<Entity, With<Speck>>) {
    warmed.other = false;
    warmed.phase = 0;
    warmed.done = true;
    for speck in &specks {
        commands.entity(speck).despawn();
    }
}

/// Registers the warm-up and covers `StandardMaterial`.
pub(super) fn plugin(app: &mut App) {
    app.init_resource::<Warm>()
        .init_resource::<Warmed>()
        .configure_sets(OnEnter(WarmUp::Hidden), Copies.after(begin))
        .add_systems(OnEnter(WarmUp::Hidden), begin)
        .add_systems(Update, count.run_if(in_state(WarmUp::Hidden)))
        .add_systems(OnExit(WarmUp::Hidden), clear);
    warm_material::<StandardMaterial>(app);
    warm_skinned(app, StandardMaterial::default);
}

#[path = "warm_sets.rs"]
mod sets;

#[cfg(test)]
#[path = "warm_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "warm_skin_tests.rs"]
mod skin_tests;
