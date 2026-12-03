//! Dressing the drawn animals in their hides: once the hide of its species is grown, an animal draws
//! its trunk, neck, tail and limbs as one skin bent by its part entities, each covering in its own
//! material, keeps its eyes, horns, jaws and wings as rigid pieces, and trades its near hide for its
//! far one with its distance. An animal that loses a part the hide draws takes its part meshes back.

use bevy::prelude::*;

use super::dress::{rigid, robe, skinned};
use super::hides::Worn;
use super::{Clad, Here, Kit, Wearer};
use crate::fauna::beast::Beast;
use crate::fauna::detail::{Refined, put, turns};
use crate::fauna::glow::lit;
use crate::player::Player;
use crate::render::Silhouette;
use crate::space::Anchor;

/// Dresses every drawn animal whose hide is grown in the hide for its distance from the robot, near
/// within its near distance, far past it, and gives an animal that can no longer wear it its part
/// meshes back.
pub fn wear(
    mut commands: Commands,
    mut kit: Kit,
    anchor: Res<Anchor>,
    robot: Query<&Transform, With<Player>>,
    beasts: Query<(Entity, &Beast, Option<&Clad>, Has<Refined>)>,
) {
    let globe = kit.terrain.globe().clone();
    let (Some(life), Ok(robot)) = (globe.life(), robot.single()) else {
        return;
    };
    let (robot, here) = (anchor.to_frame(robot.translation), (globe.seed(), life));
    for (root, beast, clad, refined) in &beasts {
        let Some(species) = life.species.get(usize::from(beast.index)) else {
            continue;
        };
        let fine = clad.map_or(refined, |c| c.near);
        let metres = beast.spot.planet(beast.motion.root.at).distance(robot);
        let near = turns(metres, species.body.length, fine).unwrap_or(fine);
        match (pick(&mut kit, here, beast, near), clad) {
            (Some((_, n)), Some(c)) if c.near == n && c.joints == beast.parts => {}
            (Some(worn), _) => clothe(&mut commands, &mut kit, here, (root, beast, clad), worn),
            (None, Some(c)) => shed(&mut commands, &mut kit, here, (root, beast, c)),
            (None, None) => {}
        }
    }
}

/// Gives the meshes of its parts back to every animal in its hide that lost a part the hide draws,
/// in the frame it lost it.
pub fn cut(mut commands: Commands, mut kit: Kit, beasts: Query<(Entity, &Beast, &Clad)>) {
    let globe = kit.terrain.globe().clone();
    let Some(life) = globe.life() else {
        return;
    };
    for (root, beast, clad) in &beasts {
        let lost = (0..beast.parts.len().min(64))
            .any(|i| clad.parts >> i & 1 == 1 && clad.joints.get(i) != beast.parts.get(i));
        if lost {
            shed(
                &mut commands,
                &mut kit,
                (globe.seed(), life),
                (root, beast, clad),
            );
        }
    }
}

/// Returns the hide `beast` should wear, near when `near` says so and the near hide is grown, else
/// the other one once grown, with whether it is the near one; nothing while neither is grown or
/// when a part the hide draws is gone.
fn pick(kit: &mut Kit, here: Here, beast: &Beast, near: bool) -> Option<(Worn, bool)> {
    let meshes = &mut *kit.stores.0;
    let asked = kit.hides.worn(here, (beast.index, near), meshes);
    let worn = match asked {
        Some(worn) => Some((worn, near)),
        None => kit
            .hides
            .worn(here, (beast.index, !near), meshes)
            .map(|w| (w, !near)),
    };
    let whole = |w: &Worn| {
        (0..beast.parts.len().min(64)).all(|i| w.parts >> i & 1 == 0 || beast.parts[i].is_some())
    };
    worn.filter(|(w, _)| whole(w))
}

/// Dresses the animal of `wearer` in the hide `worn`, near when the flag says so: its rigid parts in
/// their looks for that distance, the parts the hide draws bare, and each covering of the hide on a
/// skin entity of its own in the material of that covering. The skins it wore before go.
fn clothe(
    commands: &mut Commands,
    kit: &mut Kit,
    here: Here,
    (root, beast, clad): Wearer,
    (worn, near): (Worn, bool),
) {
    let plain = kit.looks.paints((here.1, beast.index), &mut kit.stores.1);
    rigid(commands, kit, here, (beast, &plain), (worn.parts, near));
    for skin in clad.iter().flat_map(|c| &c.skins) {
        commands.entity(*skin).try_despawn();
    }
    let lamp = lamp(here, beast).then(|| plain.get(worn.parts.trailing_zeros() as usize));
    let bent = skinned(kit, here, (root, beast));
    let blank = kit.hides.blank(&mut kit.stores.0);
    let mut skins = Vec::with_capacity(worn.pieces.len());
    for (mesh, cover) in worn.pieces {
        let paint = match lamp.flatten() {
            Some(lit) => lit.clone(),
            None => kit.finery.cover(cover, &mut kit.stores),
        };
        let skin = robe(commands, (root, beast), blank.clone());
        let look = (Mesh3d(mesh), MeshMaterial3d(paint), bent.clone());
        skins.push(commands.entity(skin).try_insert(look).id());
    }
    let dressed = Clad {
        skins,
        near,
        joints: beast.parts.clone(),
        parts: worn.parts,
    };
    let mut root = commands.entity(root);
    root.try_insert(dressed);
    match near {
        true => root.try_insert(Refined),
        false => root.try_remove::<Refined>(),
    };
}

/// Returns true when the species of `beast` glows all over, so its hide wears its lamp.
fn lamp((_, life): Here, beast: &Beast) -> bool {
    life.species
        .get(usize::from(beast.index))
        .is_some_and(|s| s.glow.is_some() && lit(s).iter().all(|g| *g))
}

/// Takes the hide off the animal of `root`, `beast`, wearing `clad`: its skin entities go and every
/// part draws its far mesh again, until the near looks dress it.
fn shed(
    commands: &mut Commands,
    kit: &mut Kit,
    here: Here,
    (root, beast, clad): (Entity, &Beast, &Clad),
) {
    for skin in &clad.skins {
        commands.entity(*skin).try_despawn();
    }
    let (planet, life) = here;
    let plain = kit.looks.paints((life, beast.index), &mut kit.stores.1);
    let meshes = (&mut *kit.stores.0, &mut *kit.stores.1);
    let far = kit
        .looks
        .parts((planet, life), beast.index, meshes)
        .to_vec();
    put(
        commands,
        beast,
        far.into_iter().zip(plain).map(|(m, s)| Some((m?, s))),
    );
    for part in beast.parts.iter().flatten() {
        commands.entity(*part).try_remove::<Silhouette>();
    }
    commands.entity(root).try_remove::<(Clad, Refined)>();
}
