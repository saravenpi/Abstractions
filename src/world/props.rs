//! The shared world material, the merged big-prop collider and spawning of a chunk's covers.

use avian3d::prelude::*;
use bevy::light::{NotShadowCaster, NotShadowReceiver};
use bevy::prelude::*;

use super::chunks::dither::Shadowless;
use super::colormap;
use super::ground::{Daylit, GroundMaterial, place_map, season_map};
use super::propmesh::grown::{slender, spread};
pub use super::propmesh::stone_trimesh_on as stone_collider_on;
use super::propmesh::{BIG, Plant, is_stone, merge_parts_on};
use super::scatter::{Placement, Rig, Scatter};
use super::shapes::FlatMesh;

mod cover;
mod flower;
mod kelp;
mod pond;
#[cfg(test)]
mod tests;

pub use cover::small_tris;

use cover::{solids, sprout};

/// Collider radius and height of every big plant, in `Plant` order; zero means no collider.
#[rustfmt::skip]
const BODIES: [[f32; 2]; BIG] = [
    [0.3, 2.0], [0.3, 2.0], [0.3, 2.0], [0.3, 2.0], [0.25, 3.0], [0.25, 2.4], [0.5, 3.0], [0.25, 2.8],
    [0.35, 3.0], [0.42, 3.0],
    [0.35, 2.8], [0.45, 0.8], [0.0, 0.0], [0.0, 0.0], [0.0, 0.0], [0.0, 0.0],
    [0.7, 0.9], [0.7, 0.9], [0.7, 0.9],
    [0.0, 0.0], [1.3, 1.8], [0.0, 0.0],
    [0.4, 0.45], [0.55, 0.85],
    [0.45, 0.85], [0.45, 0.55], [0.55, 0.9], [0.45, 0.55], [0.45, 0.8], [0.5, 0.65],
];

/// Marks the merged props of a chunk, whose collider holds the trunks of its trees and its cacti: a
/// round that strikes it throws splinters.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Timber;

/// Marks the merged stone collider of a chunk, its stones and minerals: a round that strikes it
/// throws sparks and chips.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Stone;

/// The one material every world mesh shares.
#[derive(Resource, Clone)]
pub struct PropAssets {
    /// Material colored by the lookup texture, used by terrain, props and grass.
    pub material: Handle<GroundMaterial>,
    /// Texture the material reads the light of the planet under the camera from.
    pub place: Handle<Image>,
    /// Texture the material reads the season of the planet under the camera from.
    pub season: Handle<Image>,
}

impl PropAssets {
    /// Builds the material around the color lookup texture and the texture of its light.
    pub fn new(materials: &mut Assets<GroundMaterial>, images: &mut Assets<Image>) -> Self {
        let base = StandardMaterial {
            base_color: Color::WHITE,
            base_color_texture: Some(images.add(colormap::image())),
            perceptual_roughness: 0.95,
            reflectance: 0.05,
            ..default()
        };
        let place = images.add(place_map());
        let season = images.add(season_map());
        let extension = Daylit {
            place: place.clone(),
            turf: default(),
            season: season.clone(),
            ..default()
        };
        let material = materials.add(GroundMaterial { base, extension });
        Self {
            material,
            place,
            season,
        }
    }
}

/// The merged meshes a chunk shows on top of its terrain.
pub struct Cover {
    /// Every big prop of the chunk in one mesh.
    pub props: Option<Handle<Mesh>>,
    /// Every small plant of the chunk in one mesh.
    pub grass: Option<Handle<Mesh>>,
}

/// Builds the merged mesh of every small plant of a scatter in chunk space: grass, flowers, kelp and small solids.
#[cfg(test)]
pub fn build_grass(scatter: &Scatter) -> Mesh {
    build_grass_on(scatter, &Rig::PLAIN)
}

/// Builds the merged mesh of every small plant of a scatter in the frame of `rig`.
///
/// Each plant is one rigid piece that stands along the local up at its origin: blades keep their true size,
/// kelp rises its true height and pond plants reach the sea level sphere from the pond floor. It reads only
/// its arguments and is safe on any thread.
pub fn build_grass_on(scatter: &Scatter, rig: &Rig) -> Mesh {
    let loose = scatter
        .grass
        .iter()
        .enumerate()
        .filter(|(_, p)| !p.plant.solid());
    let parts = loose.map(|(i, p)| {
        let mut m = FlatMesh::default();
        sprout(&mut m, i, p);
        (p.pos, m)
    });
    merge_parts_on(parts, &solids(scatter), rig)
}

/// Returns the radius and the height in metres of the collider of a big prop of kind `plant` at `scale`,
/// zero for a prop without one.
pub fn extent(plant: Plant, scale: f32) -> [f32; 2] {
    BODIES
        .get(plant as usize)
        .map_or([0.0; 2], |b| [b[0] * scale, b[1] * scale])
}

/// Returns the radius in metres of the ground the trunk, stem or rock of big prop `p` stands on: the radius
/// of its collider, which is as slender as the trunk of a tall grown tree.
pub fn footprint(p: &Placement) -> f32 {
    extent(p.plant, p.scale)[0] * slender(p.variant)
}

/// Returns the trunk, cactus and legacy cylinder colliders of every big prop as one compound.
#[cfg(test)]
pub fn body_collider(props: &[Placement]) -> Option<Collider> {
    cylinder_compound(props, &Rig::PLAIN, true)
}

/// Returns the trunk and cactus cylinder colliders of non-stone solid props in the frame of `rig`.
pub fn trunk_collider_on(props: &[Placement], rig: &Rig) -> Option<Collider> {
    cylinder_compound(props, rig, false)
}

/// Builds a compound of upright cylinder colliders in the frame of `rig`, including stones only when
/// `include_stones` is set. The cylinder of a tall grown tree is as slender as its trunk; that of a
/// grown plant solid all through holds its stalks, caps or shards, see [`spread`].
fn cylinder_compound(props: &[Placement], rig: &Rig, include_stones: bool) -> Option<Collider> {
    let shapes: Vec<_> = props
        .iter()
        .filter(|p| include_stones || !is_stone(p.plant))
        .filter_map(|p| {
            let [radius, height] = spread(p.variant).unwrap_or_else(|| {
                let [radius, height] = BODIES[p.plant as usize];
                [radius * slender(p.variant), height]
            });
            let (radius, height) = (radius * p.scale, height * p.scale);
            (radius > 0.0).then(|| {
                let (origin, rot) = rig.pose(p);
                let at = origin + rot * Vec3::Y * (height * 0.5);
                (at, rot, Collider::cylinder(radius, height))
            })
        })
        .collect();
    (!shapes.is_empty()).then(|| Collider::compound(shapes))
}

/// Spawns the merged props and the ground cover as children of the chunk and returns the props entity and
/// the ground cover entity.
pub fn spawn_props(
    commands: &mut Commands,
    chunk: Entity,
    material: &Handle<GroundMaterial>,
    cover: Cover,
) -> [Option<Entity>; 2] {
    let mut spawned = [None, None];
    commands.entity(chunk).with_children(|c| {
        let mat = || MeshMaterial3d(material.clone());
        if let Some(mesh) = cover.props {
            spawned[0] = Some(
                c.spawn((
                    Mesh3d(mesh),
                    mat(),
                    Transform::default(),
                    NotShadowCaster,
                    NotShadowReceiver,
                    Shadowless,
                    Timber,
                ))
                .id(),
            );
        }
        if let Some(mesh) = cover.grass {
            let part = (Mesh3d(mesh), mat(), Transform::default(), NotShadowCaster);
            spawned[1] = Some(c.spawn(part).id());
        }
    });
    spawned
}
