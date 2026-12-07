//! Tests of the pack: what the robot carries under gravity, stacks, the hotbar, making a weapon
//! from its recipe, and the pack surviving the world file.

use super::*;
use crate::craft::build::Figure;
use crate::craft::build::catalog::catalog;
use crate::craft::build::catalog_craft::craft_blueprint;
use crate::craft::matter::{Class, Mineral, WoodKind};
use crate::craft::stage::{PLANET, armed, pack, stone, tissue};
use crate::saves::WorldSave;

/// The robot carries 25 kg under 9.81 m/s², less under heavier gravity, and walks slower only
/// past 60 % of that, down to half its speed at a full load.
#[test]
fn the_load_follows_gravity() {
    assert!((capacity(9.81) - 25.0).abs() < 1e-4);
    assert!((capacity(22.0) - 25.0 * 9.81 / 22.0).abs() < 1e-4);
    assert_eq!(pace(10.0, 25.0), 1.0);
    assert_eq!(pace(15.0, 25.0), 1.0);
    assert!(pace(20.0, 25.0) < 1.0 && pace(20.0, 25.0) > 0.5);
    assert!((pace(25.0, 25.0) - 0.5).abs() < 1e-6);
    assert!((Burden::of(20.0, 22.0).room()).abs() < 1e-6);
}

/// The same material stacks, a different grade or stone does not, and stowing stops at the room.
#[test]
fn materials_stack_and_stop_at_the_room() {
    let mut pack = Pack::default();
    assert!((pack.stow(tissue(Class::Bone, 0, 1.9), 10.0) - 1.9).abs() < 1e-5);
    assert!((pack.stow(tissue(Class::Bone, 0, 1.9), 1.52) - 1.52).abs() < 1e-5);
    assert_eq!(pack.stacks.len(), 1);
    pack.stow(stone(Mineral::Flint, 1.04), 10.0);
    assert_eq!(pack.stacks.len(), 2);
    assert!((pack.mass() - 4.46).abs() < 1e-5);
    assert!(!pack.take(&stone(Mineral::Flint, 0.0).stuff, 2.0));
    assert!(pack.take(&stone(Mineral::Flint, 0.0).stuff, 1.04));
    assert_eq!(pack.stacks.len(), 1);
}

/// A slot points at one item at most, and the held slot gives the held item.
#[test]
fn the_hotbar_holds_one_item_per_slot() {
    let mut bar = Bar::default();
    bar.place(7);
    bar.place(7);
    bar.place(9);
    assert_eq!(bar.slots[..2], [Some(7), Some(9)]);
    bar.put(4, 7);
    assert_eq!((bar.slots[0], bar.slots[4]), (None, Some(7)));
    bar.select(4);
    assert_eq!(bar.held(), Some(7));
    bar.select(SLOTS);
    assert_eq!(bar.held, 4);
    bar.forget(7);
    assert_eq!(bar.held(), None);
}

/// Making the knife of the catalogue takes its sticks and its head stone, keeps the knife on the
/// hotbar with a head of that stone, and a pack without the materials makes nothing.
#[test]
fn making_consumes_the_materials() {
    let knife = catalog().iter().find(|bp| bp.id == "knife").expect("it");
    let (stick, flint) = (Stuff::Wood(WoodKind::Stick), Stuff::Mineral(Mineral::Flint));
    let mut pack = Pack::default();
    pack.add_stack(stick, WoodKind::Stick.material(), 5);
    pack.add_stack(flint, Mineral::Flint.material(), 3);
    craft_blueprint(knife, &mut pack, Mineral::Flint, 1).expect("made");
    assert_eq!((pack.count_of(&stick), pack.count_of(&flint)), (3, 2));
    let item = pack.items.first().expect("kept");
    assert!(pack.bar.slots.contains(&Some(item.id)));
    assert_eq!(item.recipe.stuff, vec![stick, flint]);
    let build = item.build().expect("it builds");
    assert_eq!(Figure::of(item.intent(), &build), Figure::Knife);
    assert_eq!(item.name(), "flint knife");
    let mut poor = Pack::default();
    assert!(craft_blueprint(knife, &mut poor, Mineral::Flint, 1).is_err());
    assert!(poor.items.is_empty());
}

/// The pack, a planet seed past i64::MAX included, survives the TOML world file.
#[test]
fn the_pack_survives_the_world_file() {
    let mut save = WorldSave {
        pack: pack(),
        ..WorldSave::default()
    };
    armed(&mut save.pack, Figure::Hammer, Mineral::Flint);
    let text = toml::to_string(&save).expect("written");
    assert!(text.contains(&PLANET.to_string()));
    let back: WorldSave = toml::from_str(&text).expect("read");
    assert_eq!(back.pack, save.pack);
}

/// Stacks cap at 64 units per slot, overflow cleanly to the next slot, and legacy continuous saves
/// migrate into the 24+6 grid automatically while keeping gravity burden slowdown.
#[test]
fn slot_grid_caps_at_64_and_migrates_legacy_saves() {
    use crate::craft::gun::GunKind;

    let mut p = Pack::default();
    let flint = Stuff::Mineral(Mineral::Flint);
    let added = p.add_stack(flint, Mineral::Flint.material(), 130);
    assert_eq!(added, 130);
    assert_eq!(p.count_of(&flint), 130);
    let filled: Vec<u16> = p
        .grid
        .iter()
        .flatten()
        .filter_map(|e| match *e {
            SlotEntry::Stack { count, .. } => Some(count),
            _ => None,
        })
        .collect();
    assert_eq!(filled, vec![64, 64, 2]);
    let gun_id = p
        .keep_gun(GunKind::FlintlockPistol, Mineral::Basalt)
        .expect("gun slot");
    assert!(p.gun(gun_id).is_some());
    assert!(Burden::of(p.mass(), 22.0).pace < 1.0);

    let legacy_toml = concat!(
        "next = 1\nkitted = true\n[[stacks]]\nstuff = { Mineral = \"Basalt\" }\nmass = 3.0\n",
        "[stacks.material]\ndensity = 3000.0\nstiffness = 60.0\nstrength = 25.0\n",
        "toughness = 2.0\nhardness = 6.0\nconductivity = 1.7\n",
    );
    let mut migrated: Pack = toml::from_str(legacy_toml).expect("legacy parse");
    migrated.ensure_grid();
    assert_eq!(migrated.count_of(&Stuff::Mineral(Mineral::Basalt)), 10);
}

/// Slot manipulation supports swap/merge, half split, hotbar quick-move, and category sorting. A
/// pick-up fills the hotbar first, so the quick-move goes from the hotbar to the pack.
#[test]
fn slot_ops_swap_split_quick_move_and_sort() {
    let mut p = Pack::default();
    p.add_stack(
        Stuff::Mineral(Mineral::Copper),
        Mineral::Copper.material(),
        10,
    );
    p.add_stack(
        Stuff::Mineral(Mineral::Basalt),
        Mineral::Basalt.material(),
        6,
    );
    assert!(p.grid[0].is_some() && p.grid[1].is_some() && p.grid[6].is_none());
    assert!(p.quick_move(0));
    assert!(p.grid[6].is_some() && p.grid[0].is_none());
    let taken = p.split_slot(6).expect("half");
    let SlotEntry::Stack { count, .. } = taken else {
        panic!("expected stack");
    };
    assert_eq!(count, 5);
    assert!(p.swap_slots(6, 8));
    p.sort_grid();
    assert!(p.grid[6].is_some() && p.grid[7].is_none() && p.grid[1].is_some());
}
