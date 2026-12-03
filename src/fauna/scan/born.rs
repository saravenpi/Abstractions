//! The birth of a wanted animal: on the ground where it stands, facing its herd's way, or where the
//! player that steers it says.

use bevy::math::DVec3;
use bevy::prelude::*;

use super::Scan;
use crate::fauna::beast::{Birth, spawn};
use crate::fauna::place::Spot;
use crate::fauna::steer::cruise;
use crate::fauna::want::{Lead, Want};
use crate::life::body::Locomotion;
use crate::life::herd::floor;
use crate::life::{Life, Species};

/// Spawns the animal `want` of `life` on the planet of seed `planet`, on the ground where it stands,
/// facing its herd's way, at `now` game seconds, and returns true; or returns false and spawns nothing
/// where its place lies under water deeper than its body wades, see [`floor`]: a land animal is never
/// drawn standing on the bed of the sea or of a pond.
pub(super) fn born(s: &mut Scan, (life, planet): (&Life, u64), want: &Want, now: f32) -> bool {
    let Some(species) = life.species.get(usize::from(want.species)) else {
        return false;
    };
    let globe = s.terrain.globe();
    let remote = s.remote.as_deref().and_then(|r| r.get(want.lead.key()));
    if remote.is_none() && globe.has_sea() && globe.height(want.dir) < floor(species) {
        return false;
    }
    let at = match remote {
        Some(target) => crate::fauna::sync::birth_pose(target, &s.terrain, &species.body),
        None => fresh(s, want, species),
    };
    let (meshes, materials) = (&mut s.stores.0, &mut s.stores.1);
    let meshes = s
        .looks
        .parts((planet, life), want.species, (meshes, materials));
    let meshes = meshes.to_vec();
    let skins = s.looks.paints((life, want.species), materials);
    let birth = Birth {
        lead: want.lead,
        species: (species, want.species),
        at,
        now,
        cave: None,
    };
    spawn(&mut s.commands, birth, &meshes, &skins);
    true
}

/// Returns the frame of the animal `want` of `species` that no other player steers, its place on the
/// ground there, or over it for a flyer, and the way it faces.
fn fresh(s: &Scan, want: &Want, species: &Species) -> (Spot, Vec3, Vec3) {
    let spot = Spot::at(want.dir, s.terrain.globe().radius());
    let lift = match species.body.locomotion {
        Locomotion::Fly | Locomotion::Swarm => cruise(&species.body),
        _ => 0.0,
    };
    let at = Vec3::new(0.0, spot.ground(&s.terrain, Vec2::ZERO) + lift, 0.0);
    (spot, at, heading(s, want, &spot))
}

/// Returns the way `want` faces in the frame `spot`: its herd's heading, or towards the carcass it
/// visits.
fn heading(s: &Scan, want: &Want, spot: &Spot) -> Vec3 {
    let way = match want.lead {
        Lead::Herd { id, .. } => s
            .herds
            .herds
            .iter()
            .find(|h| h.id == id)
            .map_or(DVec3::X, |h| h.heading),
        Lead::Visit { at, .. } => at - want.dir,
        Lead::Carcass { key, .. } => {
            spot.rot * DVec3::new((key as f64).sin(), 0.0, (key as f64).cos())
        }
    };
    (spot.rot.inverse() * way)
        .as_vec3()
        .with_y(0.0)
        .normalize_or(Vec3::NEG_Z)
}
