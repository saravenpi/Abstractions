//! Tests of folding displaced remote creatures into scan wants.

use bevy::math::DVec3;
use bevy::prelude::*;

use super::place::Spot;
use super::rig::{START, planet};
use super::senses::Stance;
use super::sync::{RemoteFauna, SyncTarget, fold_wants};
use super::tests_sync::pick_species;
use super::want::From;
use crate::life::body::Locomotion;
use crate::life::herd::Ledger;

/// Returns a calm target of `species` standing still at `pos`.
fn calm(species: u16, pos: DVec3) -> SyncTarget {
    SyncTarget {
        species,
        pos,
        vel: Vec3::ZERO,
        heading: Vec3::NEG_Z,
        stance: Stance::Calm,
        excite: 0.0,
        time: START,
    }
}

/// `fold_wants` injects living remotely owned beasts within reach and omits dead ones in `Ledger`.
#[test]
fn fold_wants_injects_live_remote_creatures_and_skips_dead() {
    let (_, globe, life) = planet(true);
    let life = life.expect("living planet");
    let walker_idx = pick_species(&life, Locomotion::Walk) as u16;
    let radius = globe.radius();
    let spot = Spot::at(DVec3::Y, radius);

    let mut remote = RemoteFauna::default();
    remote.targets.insert(
        (88, 0),
        calm(walker_idx, spot.planet(Vec3::new(20.0, 0.0, 0.0))),
    );
    remote.targets.insert(
        (88, 1),
        calm(walker_idx, spot.planet(Vec3::new(15.0, 0.0, 0.0))),
    );

    let mut ledger = Ledger::default();
    ledger.kill(88, 1, START - 10.0);
    let from = From {
        robot: DVec3::Y,
        time: START,
        radius,
    };
    let mut wants = Vec::new();
    fold_wants(&remote, (&life, &[], &ledger), from, &mut wants);
    assert_eq!(wants.len(), 1);
    assert_eq!(wants[0].lead.key(), (88, 0));
}
