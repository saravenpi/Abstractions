//! Spawning and automatic AABB scale-and-ground normalization for optional base glTF props.

use bevy::asset::LoadState;
use bevy::camera::primitives::{Aabb, MeshAabb};
use bevy::ecs::system::SystemParam;
use bevy::gltf::{Gltf, GltfAssetLabel};
use bevy::math::Affine3A;
use bevy::prelude::*;

use super::lot::Lot;
pub use super::props::{BaseProp, PROPS, PropSite};
use super::works::Kit;
use crate::skin::asset_exists;

/// Component marking a spawned glTF scene waiting to be scaled and grounded from its mesh AABB.
#[derive(Component, Debug, Clone, Copy)]
pub struct FitProp {
    /// Desired real-world height in metres.
    pub target_height: f32,
    /// Whether bottom Y should sit flush on `0.0`.
    pub grounded: bool,
}

/// Optional glTF loader resources, absent in minimal headless tests.
#[derive(SystemParam)]
pub struct ModelLoader<'w> {
    /// Asset server for loading glTF scenes.
    pub server: Option<Res<'w, AssetServer>>,
    /// glTF asset store confirming `GltfPlugin` is registered.
    pub gltfs: Option<Res<'w, Assets<Gltf>>>,
}

/// Query for descendant nodes inside a spawned glTF scene.
type NodeQuery<'w, 's> = Query<
    'w,
    's,
    (
        Option<&'static Transform>,
        Option<&'static Mesh3d>,
        Option<&'static Aabb>,
        Option<&'static Children>,
    ),
    Without<FitProp>,
>;

/// Unit corner signs of an axis-aligned bounding box.
const SIGNS: [[f32; 3]; 8] = [
    [-1.0, -1.0, -1.0],
    [1.0, -1.0, -1.0],
    [-1.0, 1.0, -1.0],
    [1.0, 1.0, -1.0],
    [-1.0, -1.0, 1.0],
    [1.0, -1.0, 1.0],
    [-1.0, 1.0, 1.0],
    [1.0, 1.0, 1.0],
];

/// Returns the uniform-scale and grounded offset transform for bounds `(min, max)` and `target_height`.
pub fn fit_transform(min: Vec3, max: Vec3, target_height: f32) -> Transform {
    let height = (max.y - min.y).max(1e-4);
    let scale = (target_height / height).max(0.0);
    let center_xz = Vec2::new(min.x + max.x, min.z + max.z) * 0.5;
    let offset = Vec3::new(-center_xz.x * scale, -min.y * scale, -center_xz.y * scale);
    Transform::from_translation(offset).with_scale(Vec3::splat(scale))
}

/// Resolves `item` into a base-frame `Transform` using `habitat`, `lot` terrain heights and `mast_top`.
pub fn prop_pose(item: &BaseProp, habitat: Affine3A, lot: &Lot, mast_top: Vec3) -> Transform {
    let rot = Quat::from_rotation_y(item.yaw_deg.to_radians());
    let hab_rot = Quat::from_mat3a(&habitat.matrix3);
    match item.site {
        PropSite::Inside | PropSite::Habitat => {
            let hab = Transform::from_matrix(Mat4::from(habitat));
            hab * Transform::from_translation(Vec3::from(item.pos)).with_rotation(rot)
        }
        PropSite::YardGround => {
            let xz = habitat.transform_point3(Vec3::new(item.pos[0], 0.0, item.pos[2]));
            let at = Vec3::new(xz.x, lot.ground(xz.x, xz.z) + item.pos[1], xz.z);
            Transform::from_translation(at).with_rotation(hab_rot * rot)
        }
        PropSite::MastTop => {
            let at = mast_top + hab_rot * Vec3::from(item.pos);
            Transform::from_translation(at).with_rotation(hab_rot * rot)
        }
    }
}

/// Resolves every entry in [`PROPS`] into its base-frame `Transform`.
pub fn resolve_poses(habitat: Affine3A, lot: &Lot, mast_top: Vec3) -> Vec<Transform> {
    PROPS
        .iter()
        .map(|item| prop_pose(item, habitat, lot, mast_top))
        .collect()
}

/// Spawns either interior (`inside == true`) or exterior (`inside == false`) existing props from `kit`.
pub fn spawn_props(
    parent: &mut ChildSpawnerCommands,
    kit: &Kit,
    server: Option<&AssetServer>,
    inside: bool,
) {
    let Some(server) = server else {
        return;
    };
    for (item, pose) in PROPS.iter().zip(&kit.props) {
        if (item.site == PropSite::Inside) != inside || !asset_exists(item.path) {
            continue;
        }
        let scene = server.load(GltfAssetLabel::Scene(0).from_asset(item.path));
        let fit = FitProp {
            target_height: item.target_height,
            grounded: item.grounded,
        };
        parent
            .spawn((Name::new(item.path), *pose, Visibility::Inherited))
            .with_child((WorldAssetRoot(scene), fit, Transform::IDENTITY));
    }
}

/// Expands `bounds` by the eight transformed corners of `aabb`.
fn expand_bounds(bounds: &mut Option<(Vec3, Vec3)>, xf: Affine3A, aabb: Aabb) {
    let (center, half) = (Vec3::from(aabb.center), Vec3::from(aabb.half_extents));
    for sign in SIGNS {
        let corner = xf.transform_point3(center + half * Vec3::from(sign));
        let next = bounds.map_or((corner, corner), |(lo, hi)| {
            (lo.min(corner), hi.max(corner))
        });
        *bounds = Some(next);
    }
}

/// Accumulates the local bounding box of all loaded descendant meshes under `children`.
fn collect_bounds(
    children: &Children,
    parent_xf: Affine3A,
    nodes: &NodeQuery,
    meshes: &Assets<Mesh>,
    bounds: &mut Option<(Vec3, Vec3)>,
) -> bool {
    for child in children.iter() {
        let Ok((xf, mesh, aabb, grandchildren)) = nodes.get(child) else {
            return false;
        };
        let local_xf = parent_xf * xf.map_or(Affine3A::IDENTITY, Transform::compute_affine);
        if let Some(mesh_3d) = mesh {
            let Some(bb) = aabb.copied().or_else(|| meshes.get(&mesh_3d.0)?.get_aabb()) else {
                return false;
            };
            expand_bounds(bounds, local_xf, bb);
        }
        if let Some(sub) = grandchildren
            && !collect_bounds(sub, local_xf, nodes, meshes, bounds)
        {
            return false;
        }
    }
    true
}

/// Scales and grounds each newly spawned [`FitProp`] scene once its meshes are ready.
pub fn fit_props(
    mut commands: Commands,
    meshes: Res<Assets<Mesh>>,
    server: Option<Res<AssetServer>>,
    mut roots: Query<(
        Entity,
        &FitProp,
        &WorldAssetRoot,
        &mut Transform,
        Option<&Children>,
    )>,
    nodes: NodeQuery,
) {
    for (entity, fit, root, mut transform, children) in &mut roots {
        if server
            .as_ref()
            .is_some_and(|s| matches!(s.load_state(&root.0), LoadState::Failed(_)))
        {
            commands.entity(entity).remove::<FitProp>();
            continue;
        }
        let Some(children) = children.filter(|c| !c.is_empty()) else {
            continue;
        };
        let mut bounds = None;
        if !collect_bounds(children, Affine3A::IDENTITY, &nodes, &meshes, &mut bounds) {
            continue;
        }
        if let Some((min, max)) = bounds {
            let mut next = fit_transform(min, max, fit.target_height);
            if !fit.grounded {
                next.translation.y -= fit.target_height * 0.5;
            }
            *transform = next;
        }
        commands.entity(entity).remove::<FitProp>();
    }
}
