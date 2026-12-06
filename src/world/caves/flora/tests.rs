//! Tests of the flora of a cave: every crystal, fungus and vine rests on the rock of the built shell,
//! and the crystals are solid where they are drawn.

use avian3d::prelude::*;
use bevy::prelude::*;

use super::feet::{crystal_foot, fungus_foot};
use super::grow::{Growth, growths};
use super::solid::{Solid, collider, parts};
use crate::world::Terrain;
use crate::world::caves::rig::{caves, shell};
use crate::world::caves::{CaveBiome, CavePlan, Cavern};

/// Metres a foot may hang over the rock under it.
const FLOAT: f32 = 0.02;

/// Metres back from a foot the test ray starts, inside the cave.
const BACK: f32 = 0.5;

/// The three flora a cave can have.
const BIOMES: [CaveBiome; 3] = [
    CaveBiome::BioluminescentGrotto,
    CaveBiome::CrystalSpire,
    CaveBiome::MycelialDepths,
];

/// Returns the points of the foot of `growth` and the way from it to the rock that holds it.
fn feet(growth: &Growth) -> (Vec<Vec3>, Vec3) {
    match *growth {
        Growth::Vine { top, .. } => (vec![top], Vec3::Y),
        Growth::Crystal {
            base, axis, size, ..
        } => (crystal_foot(base, axis, size.0).to_vec(), Vec3::NEG_Y),
        Growth::Fungus { base, size } => (fungus_foot(base, size.1).to_vec(), Vec3::NEG_Y),
    }
}

/// Returns the first caves of a few worlds, each with the collider of its built shell and its flora
/// set to every biome in turn.
fn plans() -> Vec<(Collider, CavePlan)> {
    let mut out = Vec::new();
    for terrain in [42, 7, 1234].map(Terrain::new) {
        for plan in caves(&terrain, 3) {
            let (_, _, rock) = shell(&terrain, &plan);
            for biome in BIOMES {
                out.push((
                    rock.clone(),
                    CavePlan {
                        biome,
                        ..plan.clone()
                    },
                ));
            }
        }
    }
    out
}

/// No foot of a crystal, a fungus or a vine hangs more than [`FLOAT`] over the rock of the built
/// shell, and every growth finds rock under its foot.
#[test]
fn the_flora_of_a_cave_rests_on_its_rock() {
    for (rock, plan) in plans() {
        for growth in growths(&plan) {
            let (points, toward) = feet(&growth);
            let gaps: Vec<f32> = points
                .iter()
                .filter_map(|p| {
                    let hit = rock.cast_ray(
                        Vec3::ZERO,
                        Quat::IDENTITY,
                        *p - toward * BACK,
                        toward,
                        40.0,
                        false,
                    );
                    hit.map(|(far, _)| far - BACK)
                })
                .collect();
            assert!(
                !gaps.is_empty(),
                "{growth:?} of {:?} has no rock under it",
                plan.biome
            );
            let most = gaps.iter().copied().fold(f32::MIN, f32::max);
            assert!(
                most <= FLOAT,
                "{growth:?} of {:?} floats {most} m",
                plan.biome
            );
        }
    }
}

/// A ray across the middle of every crystal meets the collider of the flora. A fungus is solid on its
/// own: see `tests_shroom`.
#[test]
fn crystals_are_solid_where_they_are_drawn() {
    for (_, plan) in plans().into_iter().filter(|(_, p)| p.biome == BIOMES[1]) {
        let solid = collider(&plan).expect("a crystal cave has a collider");
        for growth in growths(&plan) {
            let points = parts(&growth).concat();
            let middle = points.iter().copied().sum::<Vec3>() / points.len() as f32;
            let from = middle + Vec3::X * 5.0;
            let hit = solid.cast_ray(Vec3::ZERO, Quat::IDENTITY, from, Vec3::NEG_X, 10.0, true);
            assert!(hit.is_some(), "{growth:?} is not solid");
        }
    }
}

/// Vines are soft: they give no collider part.
#[test]
fn vines_stay_soft() {
    let (_, plan) = plans().swap_remove(0);
    for growth in growths(&plan) {
        assert!(matches!(growth, Growth::Vine { .. }));
        assert!(parts(&growth).is_empty());
    }
    assert!(collider(&plan).is_none());
}

/// A cave put in the world with crystals gets one static collider of its flora under its root.
#[test]
fn a_cave_put_in_the_world_gets_its_flora_collider() {
    let (_, plan) = plans().swap_remove(1);
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, super::plugin));
    let root = app.world_mut().spawn(Cavern(plan)).id();
    app.update();
    let mut found = app
        .world_mut()
        .query_filtered::<(&ChildOf, &RigidBody), (With<Solid>, With<Collider>)>();
    let found: Vec<_> = found.iter(app.world()).collect();
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].0.parent(), root);
    assert!(found[0].1.is_static());
}
