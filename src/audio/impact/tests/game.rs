//! The game side: every blow maps to its own recipe on every matter, repeats vary, a guarded blow
//! clanks, a broken guard and a kill follow the blow, and the pick and the gun pick the right sound.

use bevy::prelude::*;

use super::super::fight::{after, first, merge, parried};
use super::super::ground::knock;
use super::super::guns::reload;
use super::super::kind::{Kind, Matter};
use super::super::pick::{blow, heft_of, kind_of};
use super::super::rotor::Rotor;
use super::super::strike::Strike;
use super::super::tune::RELOAD_END;
use super::samples;
use crate::combat::{Blow, Hit, Weight};
use crate::craft::gun::GunKind;

/// Every kind of blow, in the order of the shared contract.
const BLOWS: [Blow; 8] = [
    Blow::Slash,
    Blow::Pierce,
    Blow::Blunt,
    Blow::Shot,
    Blow::Blast,
    Blow::Bite,
    Blow::Claw,
    Blow::Spit,
];

/// Returns a hit of `blow` and `weight` with `joules`, neither guarded, breaking nor killing.
fn hit(blow: Blow, weight: Weight, joules: f32) -> Hit {
    Hit {
        by: Entity::PLACEHOLDER,
        on: Entity::PLACEHOLDER,
        at: Vec3::ZERO,
        normal: Vec3::Y,
        blow,
        weight,
        joules,
        guarded: false,
        broke: false,
        killed: false,
    }
}

/// Every blow maps to a recipe of its own, and every pair of a blow and a matter to a strike that
/// keeps both.
#[test]
fn every_blow_and_matter_maps_to_a_sound() {
    let kinds: Vec<Kind> = BLOWS.iter().map(kind_of).collect();
    for (i, kind) in kinds.iter().enumerate() {
        assert!(!kinds[..i].contains(kind), "{kind:?} twice");
    }
    for b in &BLOWS {
        for matter in Matter::ALL {
            let strike = blow(b, &Weight::Heavy, 300.0, matter);
            assert_eq!(
                (strike.kind, strike.matter, strike.heft),
                (kind_of(b), matter, 1)
            );
            assert!(strike.level > 0.0);
        }
    }
    let hefts = [Weight::Light, Weight::Heavy, Weight::Crushing].map(|w| heft_of(&w));
    assert_eq!(hefts, [0, 1, 2]);
}

/// The same strike played twice in a row takes another variant, and the variants sound apart.
#[test]
fn repeats_vary() {
    let mut rotor = Rotor::default();
    let strike = Strike::of(Kind::Slash, Matter::Hide, 0.8);
    let plays: Vec<Strike> = (0..12).map(|_| rotor.turn(strike)).collect();
    assert!(
        plays
            .windows(2)
            .all(|pair| pair[0].variant != pair[1].variant)
    );
    let one = samples(plays[0], 0.2);
    let two = samples(plays[1], 0.2);
    let apart = one
        .iter()
        .zip(&two)
        .filter(|(a, b)| (*a - *b).abs() > 1e-3)
        .count();
    assert!(apart > one.len() / 10, "{apart}");
}

/// A guarded blow clanks on the guard and is quieter; a broken guard cracks and a kill falls after
/// the blow, each once.
#[test]
fn guard_break_and_kill_follow_the_blow() {
    let clean = hit(Blow::Slash, Weight::Heavy, 500.0);
    let landed = first(&clean, Matter::Hide);
    assert_eq!(landed.kind, Kind::Slash);
    assert_eq!(after(&clean, Matter::Hide, 1.0).count(), 0);
    let guarded = Hit {
        guarded: true,
        ..hit(Blow::Slash, Weight::Heavy, 500.0)
    };
    let clank = first(&guarded, Matter::Robot);
    assert!(clank.kind == Kind::Guard && clank.level < landed.level);
    let ended = Hit {
        broke: true,
        killed: true,
        ..hit(Blow::Blunt, Weight::Crushing, 900.0)
    };
    let follow: Vec<Kind> = after(&ended, Matter::Flesh, 3.0).map(|s| s.kind).collect();
    assert_eq!(follow, vec![Kind::Stagger, Kind::Kill]);
}

/// A knock breaks a piece off when the tool is hard enough, and clanks when it is not.
#[test]
fn a_soft_tool_clanks_on_hard_stone() {
    assert_eq!(knock(3, 2), Kind::Chip);
    assert_eq!(knock(2, 2), Kind::Chip);
    assert_eq!(knock(1, 4), Kind::Clank);
}

/// A reload sounds as it starts and as it ends, by the kind of gun, once each, and not when broken
/// off; a bow nocks as it starts and makes no sound at its end.
#[test]
fn a_reload_sounds_at_its_start_and_its_end() {
    let rifle = GunKind::MineralRifle;
    assert_eq!(reload(rifle, (0.0, 1.9)), Some(Kind::Bolt));
    assert_eq!(
        reload(GunKind::FlintlockPistol, (0.0, 1.3)),
        Some(Kind::Ramrod)
    );
    assert_eq!(reload(rifle, (1.2, 1.18)), None);
    assert_eq!(reload(rifle, (0.5 * RELOAD_END, 0.0)), Some(Kind::Load));
    assert_eq!(reload(rifle, (1.0, 0.0)), None);
    assert_eq!(reload(rifle, (0.0, 0.0)), None);
    assert_eq!(reload(GunKind::Bow, (0.0, 1.0)), Some(Kind::Nock));
    assert_eq!(reload(GunKind::Bow, (0.5 * RELOAD_END, 0.0)), None);
}

/// The eight pellets of one shot on one body merge into one strike of their summed energy, which
/// kills if any of them did; a pellet on another body stays apart.
#[test]
fn pellets_on_one_body_merge() {
    let body = Entity::from_raw_u32(7).expect("an entity");
    let pellet = Hit {
        on: body,
        ..hit(Blow::Shot, Weight::Light, 11.0)
    };
    let mut pellets = vec![pellet; 7];
    pellets.push(Hit {
        killed: true,
        weight: Weight::Heavy,
        ..pellet
    });
    pellets.push(hit(Blow::Shot, Weight::Light, 11.0));
    let mut merged = Vec::new();
    merge(pellets.iter(), &mut merged);
    assert_eq!(merged.len(), 2);
    assert!((merged[0].joules - 88.0).abs() < 1e-3);
    assert!(merged[0].killed && merged[0].weight == Weight::Heavy);
    assert_eq!(after(&merged[0], Matter::Hide, 1.0).count(), 1);
}

/// A guarded hit whose blow was parried plays no clank over the clang of the parry; a block does.
#[test]
fn a_parry_clangs_once() {
    let (robot, beast) = (
        Entity::from_raw_u32(1).expect("an entity"),
        Entity::from_raw_u32(2).expect("an entity"),
    );
    let guarded = Hit {
        by: beast,
        on: robot,
        guarded: true,
        ..hit(Blow::Claw, Weight::Heavy, 300.0)
    };
    assert!(parried(&guarded, &[(robot, beast)]));
    assert!(!parried(&guarded, &[]));
    let open = Hit {
        guarded: false,
        ..guarded
    };
    assert!(!parried(&open, &[(robot, beast)]));
}
