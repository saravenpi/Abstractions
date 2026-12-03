//! Tests for armor defense tiers, Aegis shield capacities, body coverage, and pack equip/unequip.

use super::{Armor, ArmorSlot};
use crate::condition::Part;
use crate::craft::matter::Mineral;
use crate::craft::pack::{Pack, SlotEntry};

/// Builds a fresh test armor piece for `slot` and `mineral`.
fn piece(slot: ArmorSlot, mineral: Mineral, shielded: bool) -> Armor {
    Armor {
        id: 0,
        slot,
        mineral,
        shielded,
        wear: 0.0,
    }
}

/// Defense follows the strength, toughness and hardness of the plate: basalt, ironstone, jade,
/// meteoric iron, corundum, osmium, moissanite, then lonsdaleite at about 82 percent. A brittle ore
/// that no smelting turns into metal guards less than the metal and the tough crystals.
#[test]
fn armor_defense_follows_the_plate_mineral() {
    let defense = |m: Mineral| piece(ArmorSlot::Chest, m, false).defense();
    let ladder = [
        Mineral::Basalt,
        Mineral::Ironstone,
        Mineral::Jade,
        Mineral::Siderite,
        Mineral::Corundum,
        Mineral::Osmium,
        Mineral::Moissanite,
        Mineral::Lonsdaleite,
    ];
    for pair in ladder.windows(2) {
        assert!(defense(pair[0]) < defense(pair[1]), "{pair:?}");
    }
    assert!(defense(Mineral::Wolframite) < defense(Mineral::Siderite));
    assert!((0.80..=0.84).contains(&defense(Mineral::Lonsdaleite)));
}

/// Full Lonsdaleite Aegis grants ~1,400 J shield, outscaling lower-tier shielded sets.
#[test]
fn aegis_shield_scales_up_to_lonsdaleite_apex() {
    let set_shield = |m: Mineral| -> f32 {
        ArmorSlot::ALL
            .into_iter()
            .map(|slot| piece(slot, m, true).shield_joules())
            .sum()
    };
    let copper = set_shield(Mineral::Copper);
    let siderite = set_shield(Mineral::Siderite);
    let corundum = set_shield(Mineral::Corundum);
    let osmium = set_shield(Mineral::Osmium);
    let lons = set_shield(Mineral::Lonsdaleite);
    assert_eq!(
        piece(ArmorSlot::Chest, Mineral::Lonsdaleite, false).shield_joules(),
        0.0
    );
    assert!(lons > osmium && osmium > corundum && corundum > siderite && siderite > copper);
    assert!(
        (lons - 1396.0).abs() < 30.0,
        "lonsdaleite shield was {lons}"
    );
}

/// Every one of the ten robot parts is covered by exactly one armor slot.
#[test]
fn every_body_part_is_covered_by_exactly_one_slot() {
    for part in Part::ALL {
        let hits = ArmorSlot::ALL
            .into_iter()
            .filter(|slot| slot.covers(part))
            .count();
        assert_eq!(hits, 1, "{part:?}");
    }
}

/// Adding, equipping, swapping, and unequipping armor updates pack defense and shield totals.
#[test]
fn pack_equip_swap_and_unequip_armor_updates_stats() {
    let mut pack = Pack::default();
    let a = pack
        .add_armor(ArmorSlot::Chest, Mineral::Basalt, false)
        .unwrap();
    let b = pack
        .add_armor(ArmorSlot::Chest, Mineral::Lonsdaleite, true)
        .unwrap();
    let slot_a = pack
        .grid
        .iter()
        .position(|s| *s == Some(SlotEntry::Armor(a)))
        .unwrap();
    let slot_b = pack
        .grid
        .iter()
        .position(|s| *s == Some(SlotEntry::Armor(b)))
        .unwrap();
    assert!(pack.equip_armor_from_slot(slot_a));
    assert_eq!(pack.total_shield_max(), 0.0);
    let low_def = pack.defense_for(Part::Torso);
    assert!(pack.equip_armor_from_slot(slot_b));
    assert_eq!(pack.grid[slot_b], Some(SlotEntry::Armor(a)));
    assert!(pack.defense_for(Part::Torso) > low_def * 3.0);
    assert!(pack.total_shield_max() > 500.0);
    assert!(pack.unequip_armor(ArmorSlot::Chest));
    assert_eq!(pack.defense_for(Part::Torso), 0.0);
    assert_eq!(pack.total_shield_max(), 0.0);
}
