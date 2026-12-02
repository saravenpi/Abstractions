//! Tests of the backpack: the rows it adds, the rule for taking it off, and the world file.

use super::*;
use crate::craft::matter::{Bag, Mineral};
use crate::saves::WorldSave;

/// A world of version 3 as 0.13 wrote it: a chestplate worn, flint in the first grid slot, and no
/// word of a backpack.
const OLD: &str = r#"name = "Reef"
seed = 5
version = 3

[pack]
next = 2
kitted = true
equipped = [0, 2, 0, 0]

[[pack.armors]]
id = 1
slot = "Chest"
mineral = "Basalt"
shielded = false
wear = 0.0

[[pack.grid]]
slot = 6

[pack.grid.entry.Stack]
count = 3

[pack.grid.entry.Stack.stuff]
Mineral = "Flint"

[pack.grid.entry.Stack.material]
density = 2600.0
stiffness = 80.0
strength = 100.0
toughness = 1.5
hardness = 7.0
conductivity = 3.0
"#;

/// Returns the stuff of `bag` as an item.
fn item(bag: Bag) -> Stuff {
    Stuff::Backpack(bag)
}

/// Returns a pack that wears `bag`, with nothing else in it.
fn wearing(bag: Bag) -> Pack {
    let mut pack = Pack::default();
    assert_eq!(pack.add_stack(item(bag), bag.material(), 1), 1);
    assert_eq!(pack.wear_backpack(BAR_SLOTS), Ok(bag));
    pack
}

/// Fills every free slot of `pack` with flint and returns how many units went in.
fn fill(pack: &mut Pack) -> u16 {
    pack.add_stack(
        Stuff::Mineral(Mineral::Flint),
        Mineral::Flint.material(),
        u16::MAX,
    )
}

/// A bare pack has 30 slots. Each backpack adds its rows of six while it is worn, the backpack
/// leaves the grid, weighs on the robot, and the new rows take items.
#[test]
fn a_backpack_raises_the_capacity() {
    assert_eq!(Pack::default().capacity(), TOTAL_SLOTS);
    assert_eq!(fill(&mut Pack::default()), 30 * STACK_MAX);
    for bag in Bag::ALL {
        let mut pack = wearing(bag);
        let slots = TOTAL_SLOTS + bag.rows() * COLUMNS;
        assert_eq!((pack.capacity(), pack.grid.len()), (slots, slots));
        assert!(slots <= MAX_SLOTS && pack.backpack == Some(bag));
        assert_eq!(pack.count_of(&item(bag)), 0);
        assert!((pack.mass() - bag.unit_mass()).abs() < 1e-6);
        assert_eq!(usize::from(fill(&mut pack)), slots * usize::from(STACK_MAX));
        assert!(pack.grid[slots - 1].is_some());
    }
    assert_eq!(Pack::default().wear_backpack(6), Err(Kept::Missing));
}

/// Taking a backpack off is refused while its rows hold an item, and while no slot is free for
/// it, and the pack is left as it was. With its rows empty and a slot free it comes off into the
/// grid and the pack is back to 30 slots.
#[test]
fn a_loaded_backpack_stays_on() {
    let mut pack = wearing(Bag::Satchel);
    pack.grid[TOTAL_SLOTS + 2] = Some(SlotEntry::Stack {
        stuff: Stuff::Mineral(Mineral::Flint),
        material: Mineral::Flint.material(),
        count: 5,
    });
    pack.sync_views();
    let before = pack.clone();
    assert_eq!(pack.take_off_backpack(), Err(Kept::Loaded));
    assert_eq!(pack, before);
    assert!(pack.swap_slots(TOTAL_SLOTS + 2, BAR_SLOTS));
    assert_eq!(pack.take_off_backpack(), Ok(Bag::Satchel));
    assert_eq!((pack.capacity(), pack.backpack), (TOTAL_SLOTS, None));
    assert_eq!(pack.count_of(&item(Bag::Satchel)), 1);
    assert_eq!(pack.count_of(&Stuff::Mineral(Mineral::Flint)), 5);
    assert_eq!(pack.take_off_backpack(), Err(Kept::Missing));

    let mut full = wearing(Bag::Satchel);
    fill(&mut full);
    for slot in TOTAL_SLOTS..full.capacity() {
        full.grid[slot] = None;
    }
    full.sync_views();
    let before = full.clone();
    assert_eq!(full.take_off_backpack(), Err(Kept::Full));
    assert_eq!(full, before);
    assert!(!Kept::Loaded.why().is_empty() && !Kept::Full.why().is_empty());
}

/// Putting on another backpack hands the worn one back as an item. A smaller one is refused while
/// the rows it would take away hold items.
#[test]
fn backpacks_swap_when_the_rows_allow_it() {
    let mut pack = wearing(Bag::Satchel);
    pack.add_stack(item(Bag::Expedition), Bag::Expedition.material(), 1);
    assert_eq!(pack.wear_backpack(BAR_SLOTS), Ok(Bag::Expedition));
    assert_eq!(pack.capacity(), TOTAL_SLOTS + 3 * COLUMNS);
    assert_eq!(pack.count_of(&item(Bag::Satchel)), 1);
    let last = pack.capacity() - 1;
    pack.grid[last] = Some(SlotEntry::Stack {
        stuff: Stuff::Mineral(Mineral::Flint),
        material: Mineral::Flint.material(),
        count: 1,
    });
    pack.sync_views();
    let before = pack.clone();
    assert_eq!(pack.wear_backpack(BAR_SLOTS), Err(Kept::Loaded));
    assert_eq!(pack, before);
    assert!(pack.swap_slots(last, BAR_SLOTS + 1));
    assert_eq!(pack.wear_backpack(BAR_SLOTS), Ok(Bag::Satchel));
    assert_eq!(pack.capacity(), TOTAL_SLOTS + COLUMNS);
    assert_eq!(pack.count_of(&item(Bag::Expedition)), 1);
}

/// The worn backpack and what its rows hold survive the world file, and a backpack worn with
/// empty rows gets its rows back when the pack is loaded.
#[test]
fn the_backpack_survives_the_world_file() {
    let mut pack = wearing(Bag::Rucksack);
    let empty: Pack = toml::from_str(&toml::to_string(&pack).expect("written")).expect("read");
    assert_eq!((empty.backpack, empty.capacity()), (pack.backpack, 30));
    let mut loaded = empty.clone();
    loaded.ensure_grid();
    assert_eq!(loaded, pack);
    fill(&mut pack);
    let save = WorldSave {
        pack: pack.clone(),
        ..WorldSave::default()
    };
    let back: WorldSave = toml::from_str(&toml::to_string(&save).expect("written")).expect("read");
    assert_eq!(back.pack, pack);
    assert_eq!(back.pack.capacity(), TOTAL_SLOTS + 2 * COLUMNS);
}

/// A world saved by 0.13, before backpacks, loads with its armor and its stacks, no backpack and
/// the 30 slots it always had.
#[test]
fn an_old_save_loads_with_no_backpack() {
    let old: WorldSave = toml::from_str(OLD).expect("a 0.13 world reads");
    let mut pack = old.pack;
    pack.ensure_grid();
    assert_eq!((pack.backpack, pack.capacity()), (None, TOTAL_SLOTS));
    assert_eq!(pack.count_of(&Stuff::Mineral(Mineral::Flint)), 3);
    assert_eq!(pack.equipped, [None, Some(1), None, None]);
    assert!(pack.armor(1).is_some());
    let text = toml::to_string(&pack).expect("written");
    assert!(!text.contains("backpack"), "{text}");
}
