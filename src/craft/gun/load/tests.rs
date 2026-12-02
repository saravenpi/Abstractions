//! Tests of loads: which guns fire which, their names, their wire numbers and their stacks.

use super::{LOADS, Load, fits, round_name};
use crate::craft::gun::{Ammo, GunKind, KINDS};
use crate::craft::matter::Stuff;

/// Every gun fires its plain round; the bow and bullet guns every load but the shotgun no
/// explosive; the launcher poison, fire and shock shells; the charge beam shock cells.
#[test]
fn each_gun_fires_the_loads_its_round_takes() {
    for kind in KINDS {
        assert!(fits(kind, Load::Plain), "{kind:?}");
    }
    assert!(LOADS.iter().all(|l| fits(GunKind::Bow, *l)));
    assert!(LOADS.iter().all(|l| fits(GunKind::MineralRifle, *l)));
    assert!(!fits(GunKind::Shotgun, Load::Explosive));
    assert!(fits(GunKind::Shotgun, Load::Piercing));
    let shells: Vec<Load> = LOADS
        .into_iter()
        .filter(|l| fits(GunKind::Launcher, *l))
        .collect();
    assert_eq!(shells, [Load::Plain, Load::Poison, Load::Fire, Load::Shock]);
    let cells: Vec<Load> = LOADS
        .into_iter()
        .filter(|l| fits(GunKind::ChargeBeam, *l))
        .collect();
    assert_eq!(cells, [Load::Plain, Load::Shock]);
}

/// A load keeps its number on the wire, and an unknown number reads as the plain round.
#[test]
fn load_codes_round_trip() {
    for load in LOADS {
        assert_eq!(Load::of_code(load.code()), load);
        assert!(load.code() < 8, "three bits carry it");
    }
    assert_eq!(Load::of_code(200), Load::Plain);
}

/// Every round a gun fires has a name with its load in it, and a slot holds fewer special rounds
/// than plain ones, the explosive fewest.
#[test]
fn rounds_have_names_and_smaller_stacks() {
    for kind in KINDS {
        let ammo = kind.stats().ammo;
        for load in LOADS.into_iter().filter(|l| fits(kind, *l)) {
            let name = round_name(ammo, load);
            assert!(!name.is_empty(), "{kind:?} {load:?}");
            if load != Load::Plain {
                assert!(name.starts_with(load.word()), "{name}");
                assert!(
                    Stuff::Round(ammo, load).stack() < Stuff::Bullet(load.core().unwrap()).stack()
                );
            }
        }
    }
    let least = LOADS.into_iter().map(Load::stack).min();
    assert_eq!(least, Some(Load::Explosive.stack()));
    assert_eq!(Stuff::Round(Ammo::Arrow, Load::Explosive).stack(), 8);
}

/// Each special round has a core stone, a tracer colour and a blow of its own beside the shot.
#[test]
fn special_rounds_read_apart() {
    for load in LOADS.into_iter().skip(1) {
        assert!(load.core().is_some() && load.hint().is_some(), "{load:?}");
    }
    assert_eq!(Load::Plain.blow(false), crate::combat::Blow::Shot);
    assert_eq!(Load::Piercing.blow(false), crate::combat::Blow::Pierce);
    assert_eq!(Load::Poison.blow(false), crate::combat::Blow::Spit);
    assert_eq!(Load::Fire.blow(true), crate::combat::Blow::Blast);
}
