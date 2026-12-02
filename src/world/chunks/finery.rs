//! Putting the near look on: the two materials of near plants, made once, and the frame a chunk whose near
//! meshes are built takes them.

use bevy::camera::primitives::Aabb;
use bevy::prelude::*;
use bevy::tasks::{block_on, futures_lite::future::poll_once};

use super::build::render_only;
use super::fine::{Refined, Refining};
use super::spawn::Spawner;
use crate::world::ground::GroundMaterial;
use crate::world::propmesh::cover::materials;
use crate::world::props::PropAssets;

/// The two materials of near plants, made the first time a near look is ready.
#[derive(Resource, Clone)]
pub struct Finery {
    /// The material of wood and of the props that keep their plain facets.
    wood: Handle<GroundMaterial>,
    /// The material of leaves and petals.
    leaf: Handle<GroundMaterial>,
}

/// The stores the materials of near plants are added to.
type Stores<'w> = (
    ResMut<'w, Assets<GroundMaterial>>,
    ResMut<'w, Assets<Image>>,
);

/// Returns the materials of near plants: those of `held`, or new ones lit like the ground of `assets`, which
/// are kept from now on.
fn looks(
    commands: &mut Commands,
    held: Option<Res<Finery>>,
    assets: &PropAssets,
    stores: &mut Stores,
) -> Finery {
    if let Some(held) = held {
        return (*held).clone();
    }
    let [wood, leaf] = materials(assets, &mut stores.1).map(|m| stores.0.add(m));
    let made = Finery { wood, leaf };
    commands.insert_resource(made.clone());
    made
}

/// Gives the props of one chunk whose near meshes are built their near look: the wood on the props entity,
/// the leaves on a new child of it. A look built for a mesh the props no longer wear is thrown away.
pub fn dress_props(
    mut commands: Commands,
    mut spawner: Spawner,
    mut stores: Stores,
    finery: Option<Res<Finery>>,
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
    let looks = looks(&mut commands, finery, &spawner.assets, &mut stores);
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
