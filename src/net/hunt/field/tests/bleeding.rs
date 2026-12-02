//! The wounds and the attacks of animals on the network.

use abstractions_net::log::PlayerId as Wired;
use abstractions_net::wire::Act;
use bevy::prelude::*;

use super::rig::{acts, app};
use crate::fauna::bleed::{Bled, Cut};
use crate::fauna::{Attacking, Creature, Kind, Move};
use crate::life::SpeciesId;

/// A cut a blow of this machine opened goes out as a wound of the animal that was cut.
#[test]
fn a_cut_goes_out_as_a_wound() {
    let (mut app, script) = app();
    let creature = Creature {
        species: SpeciesId {
            planet: 1,
            index: 0,
        },
        herd: 11,
        slot: 2,
    };
    let victim = app.world_mut().spawn(creature).id();
    let cut = Cut {
        part: 4,
        at: Vec3::ZERO,
        normal: Vec3::Y,
        width: 0.03,
        depth: 0.05,
        major: true,
        age: 0.0,
        owed: 0.0,
        plugged: false,
    };
    app.world_mut().write_message(Bled { victim, cut });
    app.update();
    let all = acts(&script);
    let [Act::Wound { animal, wound }] = all.as_slice() else {
        panic!("one wound");
    };
    assert_eq!((animal.herd, animal.slot), (11, 2));
    assert_eq!((wound.part, wound.vessel, wound.plugged), (4, 1, false));
}

/// An attack an animal starts against this robot goes out once, with this player as its target.
#[test]
fn an_attack_goes_out_with_its_target() {
    let (mut app, script) = app();
    let creature = Creature {
        species: SpeciesId {
            planet: 1,
            index: 0,
        },
        herd: 11,
        slot: 2,
    };
    app.world_mut()
        .spawn((creature, Attacking::begin(Kind::Bite, 1.0, 9.8)));
    app.update();
    app.update();
    let all = acts(&script);
    let [Act::Attack(attack)] = all.as_slice() else {
        panic!("one attack");
    };
    assert_eq!(
        attack.kind,
        Kind::ORDER.iter().position(|k| *k == Kind::Bite).unwrap() as u8
    );
    assert_eq!(attack.target, Some(Wired(3)));
}

/// A grab, one of the moves added in 0.14, goes out under its own number and comes back as a grab.
#[test]
fn a_new_move_goes_out_under_its_own_number() {
    let (mut app, script) = app();
    let creature = Creature {
        species: SpeciesId {
            planet: 1,
            index: 0,
        },
        herd: 12,
        slot: 1,
    };
    let grab = Attacking::of(Move::Grab, (2.0, false), (9.8, 1.0));
    app.world_mut().spawn((creature, grab));
    app.update();
    app.update();
    let all = acts(&script);
    let [Act::Attack(attack)] = all.as_slice() else {
        panic!("one attack");
    };
    assert_eq!(attack.kind, 8);
    assert_eq!(Move::of_code(attack.kind), Some(Move::Grab));
}

/// The cuts of one frame on one part of an animal go out as one wound, the deepest.
#[test]
fn cuts_of_one_frame_go_out_as_the_deepest() {
    let (mut app, script) = app();
    let victim = app.world_mut().spawn(creature(11, 2)).id();
    let cut = |part, depth| Cut {
        part,
        at: Vec3::ZERO,
        normal: Vec3::Y,
        width: 0.01,
        depth,
        major: false,
        age: 0.0,
        owed: 0.0,
        plugged: false,
    };
    for cut in [cut(4, 0.02), cut(4, 0.06), cut(4, 0.03), cut(5, 0.01)] {
        app.world_mut().write_message(Bled { victim, cut });
    }
    app.update();
    let wounds: Vec<(u8, f32)> = acts(&script)
        .into_iter()
        .filter_map(|act| match act {
            Act::Wound { wound, .. } => Some((wound.part, wound.depth)),
            _ => None,
        })
        .collect();
    assert_eq!(wounds, [(4, 0.06), (5, 0.01)]);
}

/// Returns member `slot` of herd `herd` of species 0 on planet 1.
fn creature(herd: u64, slot: u8) -> Creature {
    Creature {
        species: SpeciesId {
            planet: 1,
            index: 0,
        },
        herd,
        slot,
    }
}
