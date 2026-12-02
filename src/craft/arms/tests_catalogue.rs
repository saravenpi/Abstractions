//! Catalogue tests: enough weapons of each kind, each with a workshop recipe, a moveset and hints
//! that match its family.

use super::tune::GUN_TRIANGLES;
use super::{Family, MOVESETS, WEAPONS, moveset, moveset_of, weapon};
use crate::combat::{Blow, Weight};
use crate::craft::build::Figure;
use crate::craft::build::catalog::{BlueprintOutput, catalog};
use crate::craft::gun::mesh::{gun_tris, muzzle};
use crate::craft::gun::{GunKind, KINDS};
use crate::craft::matter::Mineral;

/// Returns the rank of `weight`, lightest first.
fn rank(weight: &Weight) -> u8 {
    match weight {
        Weight::Light => 0,
        Weight::Heavy => 1,
        Weight::Crushing => 2,
    }
}

/// The catalogue holds at least eight hand weapons and six guns, every figure and every gun kind.
#[test]
fn catalogue_is_wide_enough() {
    let hand = WEAPONS
        .iter()
        .filter(|w| matches!(w.family, Family::Hand(_)))
        .count();
    let ranged = WEAPONS.len() - hand;
    assert!(hand >= 8, "{hand} hand weapons");
    assert!(ranged >= 6, "{ranged} guns");
    for figure in Figure::ALL {
        assert!(weapon(Family::Hand(figure)).is_some(), "{figure:?} missing");
    }
    for kind in KINDS {
        assert!(weapon(Family::Ranged(kind)).is_some(), "{kind:?} missing");
    }
}

/// Every weapon has a workshop recipe that makes exactly its family.
#[test]
fn every_weapon_has_a_recipe_of_its_family() {
    for arm in &WEAPONS {
        let found = catalog().iter().find(|bp| bp.id == arm.recipe);
        let bp = found.unwrap_or_else(|| panic!("no recipe {}", arm.recipe));
        let made = match bp.output {
            BlueprintOutput::Melee(figure) => Some(Family::Hand(figure)),
            BlueprintOutput::Firearm(kind) => Some(Family::Ranged(kind)),
            _ => None,
        };
        assert_eq!(made, Some(arm.family), "{}", arm.name);
        assert!(!bp.inputs.is_empty());
    }
}

/// Every weapon plays an animation family of the motion stream (1 to 13, twin blades 7 aside),
/// guns on the family their sounds use, and has a timing table of its own; names are unique.
#[test]
fn every_weapon_has_a_moveset_and_its_own_timing() {
    for (i, arm) in WEAPONS.iter().enumerate() {
        assert!(
            (1..=13).contains(&arm.moveset) && arm.moveset != 7,
            "{}",
            arm.name
        );
        assert_eq!(moveset_of(arm.family), arm.moveset);
        if let Family::Ranged(kind) = arm.family {
            assert_eq!(arm.moveset, kind.family(), "{}", arm.name);
        }
        assert!(moveset(arm.timing).is_some(), "{} has no timing", arm.name);
        for other in &WEAPONS[i + 1..] {
            assert_ne!(arm.name, other.name);
            assert_ne!(arm.timing, other.timing);
        }
    }
    assert_eq!(MOVESETS.len(), WEAPONS.len());
}

/// Guns land shots, a blast or an arrow; hand weapons never land a shot or a blast; a heavy move
/// never lands lighter than a light one.
#[test]
fn hints_match_the_family() {
    for arm in &WEAPONS {
        let shot = matches!(arm.hint.blow, Blow::Shot | Blow::Blast);
        let pierce = matches!(arm.hint.blow, Blow::Pierce);
        match arm.family {
            Family::Hand(_) => assert!(!shot, "{}", arm.name),
            Family::Ranged(_) => assert!(shot || pierce, "{}", arm.name),
        }
        assert!(
            rank(&arm.hint.light) <= rank(&arm.hint.heavy),
            "{}",
            arm.name
        );
    }
}

/// Every gun mesh stays within its triangle budget, and the muzzle of each new gun sits at the
/// front of its mesh, where the rounds leave.
#[test]
fn every_gun_mesh_is_in_budget_with_its_muzzle_in_front() {
    for kind in KINDS {
        let tris = gun_tris(kind, Mineral::Ironstone);
        assert!(
            tris.len() > 12 && tris.len() <= GUN_TRIANGLES,
            "{kind:?}: {}",
            tris.len()
        );
        let front = tris
            .iter()
            .flat_map(|tri| tri.v)
            .map(|v| v.z)
            .fold(f32::MAX, f32::min);
        let old = matches!(kind, GunKind::FlintlockPistol | GunKind::MineralRifle);
        assert!(muzzle(kind).z < 0.0, "{kind:?}");
        assert!(
            old || (muzzle(kind).z - front).abs() < 0.03,
            "{kind:?}: {front}"
        );
    }
}
