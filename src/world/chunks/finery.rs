//! Putting the near look on: the two materials of near plants, made once, the frame a chunk whose near
//! meshes are built takes them, and the fade and the shadow the leaves copy from their props.

use bevy::camera::primitives::Aabb;
use bevy::camera::visibility::VisibilityRange;
use bevy::light::NotShadowCaster;
use bevy::prelude::*;
use bevy::tasks::{block_on, futures_lite::future::poll_once};

use super::build::render_only;
use super::dither::redither;
use super::fine::{Refined, Refining};
use super::spawn::Spawner;
use crate::world::blades::BladeAssets;
use crate::world::ground::GroundMaterial;
use crate::world::propmesh::cover::{LeafMaterial, materials};
use crate::world::props::PropAssets;

/// The two materials of near plants, made the first time a near look is ready.
#[derive(Resource, Clone)]
pub struct Finery {
    /// The material of wood and of the props that keep their plain facets.
    wood: Handle<GroundMaterial>,
    /// The material of leaves and petals.
    leaf: Handle<LeafMaterial>,
}

/// The stores the materials of near plants are added to.
type Stores<'w> = (
    ResMut<'w, Assets<GroundMaterial>>,
    ResMut<'w, Assets<LeafMaterial>>,
    ResMut<'w, Assets<Image>>,
);

/// What the leaves of a near look copy from their props: the fade and whether they cast a shadow.
type Worn = (Option<&'static VisibilityRange>, Has<NotShadowCaster>);

/// Returns the materials of near plants: those of `held`, or new ones lit like the ground of `assets`, the
/// leaves swaying in the wind of the texture `wind`, which are kept from now on.
fn looks(
    commands: &mut Commands,
    held: Option<Res<Finery>>,
    (assets, wind): (&PropAssets, &Handle<Image>),
    stores: &mut Stores,
) -> Finery {
    if let Some(held) = held {
        return (*held).clone();
    }
    let (wood, leaf) = materials(assets, wind.clone(), &mut stores.2);
    let made = Finery {
        wood: stores.0.add(wood),
        leaf: stores.1.add(leaf),
    };
    commands.insert_resource(made.clone());
    made
}

/// Gives the props of one chunk whose near meshes are built their near look: the wood on the props entity,
/// the leaves on a new child of it. A look built for a mesh the props no longer wear is thrown away.
pub fn dress_props(
    mut commands: Commands,
    mut spawner: Spawner,
    mut stores: Stores,
    (finery, blades): (Option<Res<Finery>>, Res<BladeAssets>),
    mut building: Query<(Entity, &mut Refining, &Mesh3d, Option<&Aabb>)>,
) {
    let mut all = building.iter_mut();
    let Some((entity, mut refining, mesh, bounds)) = all.find(|b| b.1.task.is_finished()) else {
        return;
    };
    commands.entity(entity).try_remove::<Refining>();
    let built = block_on(poll_once(&mut refining.task));
    let Some(near) = built.filter(|_| mesh.0 == refining.plain) else {
        return;
    };
    let lit = (&*spawner.assets, &blades.wind);
    let looks = looks(&mut commands, finery, lit, &mut stores);
    let leaves = near.leaf.map(|leaf| {
        let mesh = Mesh3d(spawner.meshes.add(render_only(leaf)));
        let part = (mesh, MeshMaterial3d(looks.leaf), Transform::default());
        commands.spawn((part, ChildOf(entity))).id()
    });
    let wood = spawner.meshes.add(render_only(near.wood));
    let refined = Refined {
        plain: refining.plain.clone(),
        bounds: bounds.copied(),
        wood: wood.clone(),
        leaves,
    };
    let mut props = commands.entity(entity);
    props.try_insert((Mesh3d(wood), MeshMaterial3d(looks.wood), refined));
    if let Some(aabb) = near.aabb {
        props.try_insert(aabb);
    }
}

/// Keeps the leaves of every near look in step with their props: they fade in and out by the same range,
/// and cast a shadow while their props do. A range that comes or goes redraws the leaves through
/// [`redither`], since Bevy picks the dithered pipeline only when a mesh changes: leaves left on it with no
/// range would discard every pixel, and leaves left off it would never fade.
pub fn match_leaves(
    mut commands: Commands,
    dressed: Query<(&Refined, Worn)>,
    leaves: Query<Worn, Without<Refined>>,
) {
    for (refined, (range, dark)) in &dressed {
        let Some((child, Ok((held, was)))) = refined.leaves.map(|e| (e, leaves.get(e))) else {
            continue;
        };
        if held.is_some() != range.is_some() {
            redither(&mut commands, child, range.cloned());
        } else if let Some(range) = range.filter(|_| held != range) {
            commands.entity(child).try_insert(range.clone());
        }
        let mut leaf = commands.entity(child);
        match (dark, was) {
            (true, false) => leaf.try_insert(NotShadowCaster),
            (false, true) => leaf.try_remove::<NotShadowCaster>(),
            _ => &mut leaf,
        };
    }
}

#[cfg(test)]
#[path = "tests_finery.rs"]
mod tests;
