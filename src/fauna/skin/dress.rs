//! The pieces of an animal in its hide: its rigid parts in their looks, the parts the hide draws
//! bare but for the box the hits read, the entity that draws the hide and its joints.

use bevy::camera::visibility::DynamicSkinnedMeshBounds;
use bevy::mesh::skinning::SkinnedMesh;
use bevy::prelude::*;

use super::mesh::bounds;
use super::{Here, Kit, Wearer};
use crate::fauna::beast::Beast;
use crate::fauna::detail::{Dress, put};
use crate::life::body::Part;
use crate::render::Silhouette;
use crate::world::dither::{LEVELS, range};

/// Dresses the parts of `beast` for its distance, near when `near` says so, with `plain` the
/// materials its parts are drawn with from afar: the parts out of `mask`, one bit per part index,
/// in their own looks, the parts in it bare.
pub fn rigid(
    commands: &mut Commands,
    kit: &mut Kit,
    here: Here,
    (beast, plain): (&Beast, &[Handle<StandardMaterial>]),
    (mask, near): (u64, bool),
) {
    let (planet, life) = here;
    let meshes = (&mut *kit.stores.0, &mut *kit.stores.1);
    let far = kit
        .looks
        .parts((planet, life), beast.index, meshes)
        .to_vec();
    let looks: Vec<Dress> = match near {
        true => kit
            .finery
            .dress(here, beast.index, plain, &mut kit.stores)
            .to_vec(),
        false => far
            .iter()
            .zip(plain)
            .map(|(m, s)| Some((m.clone()?, s.clone())))
            .collect(),
    };
    let own = looks.into_iter().enumerate();
    put(
        commands,
        beast,
        own.map(|(i, look)| look.filter(|_| mask >> i & 1 == 0)),
    );
    let parts = &life.species[usize::from(beast.index)].body.parts;
    bare(commands, (beast, parts), (&far, mask));
}

/// Returns the skinning of the hide of `beast` under `root`: the inverse bind poses of its species
/// and its part entities as joints, its root standing in for a part it has no entity for, which the
/// hide never weighs.
pub fn skinned(kit: &mut Kit, (_, life): Here, (root, beast): (Entity, &Beast)) -> SkinnedMesh {
    let species = (beast.index, &life.species[usize::from(beast.index)]);
    SkinnedMesh {
        inverse_bindposes: kit.hides.binds(species, &mut kit.binds).unwrap_or_default(),
        joints: beast.parts.iter().map(|p| p.unwrap_or(root)).collect(),
    }
}

/// Takes the meshes off the parts of `beast` in `mask`, one bit per part index, which the hide now
/// draws: each keeps the box of its plain shape of `parts` for the hits and names its far mesh of
/// `far` for the outline. The other parts draw their own mesh, and the outline follows it.
fn bare(
    commands: &mut Commands,
    (beast, parts): (&Beast, &[Part]),
    (far, mask): (&[Option<Handle<Mesh>>], u64),
) {
    for (i, entity) in beast.parts.iter().enumerate() {
        let (Some(entity), Some(part)) = (entity, parts.get(i)) else {
            continue;
        };
        let mut part_entity = commands.entity(*entity);
        match (mask >> i.min(63) & 1 == 1, far.get(i).cloned().flatten()) {
            (true, Some(mesh)) => {
                part_entity.try_remove::<(Mesh3d, MeshMaterial3d<StandardMaterial>)>();
                part_entity.try_insert((bounds(part), Silhouette(mesh)));
            }
            _ => {
                part_entity.try_remove::<Silhouette>();
            }
        }
    }
}

/// Returns the entity that draws the hide of the animal of `wearer`: the one it has, or a new child
/// of its root faded as the animal is, that names the empty mesh `blank` as its silhouette.
pub fn robe(commands: &mut Commands, (root, beast, clad): Wearer, blank: Handle<Mesh>) -> Entity {
    if let Some(clad) = clad {
        return clad.skin;
    }
    let shown = (beast.fade.level < LEVELS).then(|| range(beast.fade.way, beast.fade.level));
    let marks = (
        Name::new("Hide"),
        DynamicSkinnedMeshBounds,
        Silhouette(blank),
    );
    let placed = (Transform::default(), Visibility::default(), ChildOf(root));
    let mut skin = commands.spawn((marks, placed));
    if let Some(shown) = shown {
        skin.insert(shown);
    }
    skin.id()
}
