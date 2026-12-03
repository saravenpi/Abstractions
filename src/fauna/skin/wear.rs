//! Dressing the drawn animals in their hides: once the hide of its species is grown, an animal draws
//! its trunk, neck, tail and limbs as one skin bent by its part entities, keeps its eyes, horns, jaws
//! and wings as rigid pieces, and trades its near hide for its far one with its distance. An animal
//! that loses a part the hide draws takes the meshes of its parts back.

use bevy::prelude::*;

use super::dress::{rigid, robe, skinned};
use super::hides::Worn;
use super::{Clad, Here, Kit, Wearer};
use crate::fauna::beast::Beast;
use crate::fauna::detail::{Refined, put, turns};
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
/// their looks for that distance, the parts the hide draws bare, and the hide on its skin entity.
fn clothe(
    commands: &mut Commands,
    kit: &mut Kit,
    here: Here,
    wearer: Wearer,
    (worn, near): (Worn, bool),
) {
    let (root, beast, _) = wearer;
    let plain = kit.looks.paints((here.1, beast.index), &mut kit.stores.1);
    rigid(commands, kit, here, (beast, &plain), (worn.parts, near));
    let paint = plain
        .get(worn.parts.trailing_zeros() as usize)
        .cloned()
        .unwrap_or_default();
    let skin = robe(commands, wearer, kit.hides.blank(&mut kit.stores.0));
    let look = (
        Mesh3d(worn.mesh),
        MeshMaterial3d(paint),
        skinned(kit, here, (root, beast)),
    );
    commands.entity(skin).try_insert(look);
    let dressed = Clad {
        skin,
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

/// Takes the hide off the animal of `root`, `beast`, wearing `clad`: its skin entity goes and every
/// part draws its far mesh again, until the near looks dress it.
fn shed(
    commands: &mut Commands,
    kit: &mut Kit,
    here: Here,
    (root, beast, clad): (Entity, &Beast, &Clad),
) {
    commands.entity(clad.skin).try_despawn();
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
