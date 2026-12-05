//! The pieces of an animal in its hide: its rigid parts in their looks, the parts the hide draws
//! bare but for the box the hits read, the entities that draw the hide, the shells of its fur and
//! the trim of its head, and their joints.

use bevy::camera::visibility::DynamicSkinnedMeshBounds;
use bevy::mesh::skinning::SkinnedMesh;
use bevy::prelude::*;

use super::hides::{Trims, Worn};
use super::mesh::bounds;
use super::{Here, Kit};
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

/// Spawns a skin entity under the animal of `root`, `beast`, with the empty `blank` silhouette so
/// the outline follows the parts, bounds that follow the pose, and the fade of the animal.
pub fn robe(
    commands: &mut Commands,
    (root, beast): (Entity, &Beast),
    blank: Handle<Mesh>,
) -> Entity {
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

/// Spawns the skins of the hide `worn` under the animal of `root`, `beast`, and returns them: one
/// per covering in the hide material of that covering, the shells of its fur in the tuft material,
/// and the trims of its head and its jaw. An animal that glows all over wears `lamp` on every
/// covering instead, and no shells, which its lamp could not cut into locks.
pub fn drape(
    commands: &mut Commands,
    kit: &mut Kit,
    here: Here,
    (root, beast): (Entity, &Beast),
    (worn, lamp): (Worn, Option<Handle<StandardMaterial>>),
) -> Vec<Entity> {
    let bent = skinned(kit, here, (root, beast));
    let blank = kit.hides.blank(&mut kit.stores.0);
    let mut skins = Vec::with_capacity(worn.pieces.len() + 1);
    for (mesh, cover) in worn.pieces {
        let skin = robe(commands, (root, beast), blank.clone());
        let mut entity = commands.entity(skin);
        entity.try_insert((Mesh3d(mesh), bent.clone()));
        match &lamp {
            Some(lit) => entity.try_insert(MeshMaterial3d(lit.clone())),
            None => {
                let pelt = kit.finery.covers().hide(cover, &mut kit.pelts);
                entity.try_insert(MeshMaterial3d(pelt))
            }
        };
        skins.push(skin);
    }
    if let (Some(mesh), None) = (worn.tufts, &lamp) {
        let skin = robe(commands, (root, beast), blank.clone());
        let fur = MeshMaterial3d(kit.finery.covers().tufts(&mut kit.furs));
        commands.entity(skin).try_insert((Mesh3d(mesh), fur, bent));
        skins.push(skin);
    }
    skins.extend(trimmed(commands, kit, beast, (worn.trims, lamp, blank)));
    skins
}

/// Spawns the trims of the heads and the jaws whose surface the hide of `beast` took, each a rigid
/// mesh under its part with the fade of the animal, and returns them: in the plain material of the
/// covering of the part, or in `lamp` on an animal that glows all over. Each names the empty
/// `blank` as its silhouette, so the outline follows the part.
fn trimmed(
    commands: &mut Commands,
    kit: &mut Kit,
    beast: &Beast,
    (trims, lamp, blank): (Trims, Option<Handle<StandardMaterial>>, Handle<Mesh>),
) -> Vec<Entity> {
    let shown = (beast.fade.level < LEVELS).then(|| range(beast.fade.way, beast.fade.level));
    let mut skins = Vec::with_capacity(trims.len());
    for (index, mesh, cover) in trims {
        let Some(part) = beast.parts.get(index).copied().flatten() else {
            continue;
        };
        let stores = (&mut *kit.stores.2, &mut *kit.stores.1);
        let paint = match &lamp {
            Some(lit) => lit.clone(),
            None => kit.finery.covers().paint(cover, stores),
        };
        let look = (Mesh3d(mesh), MeshMaterial3d(paint));
        let marks = (Name::new("Trim"), Silhouette(blank.clone()));
        let placed = (Transform::default(), Visibility::default(), ChildOf(part));
        let mut skin = commands.spawn((look, marks, placed));
        if let Some(shown) = shown.clone() {
            skin.insert(shown);
        }
        skins.push(skin.id());
    }
    skins
}
