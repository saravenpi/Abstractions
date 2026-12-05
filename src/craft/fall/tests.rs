//! Tests of the fall: the gear lands in the cache, keeps its mass and comes back.

use super::show::{regain, regained};
use super::{Cache, Left, fallen, leave};
use crate::craft::Pack;
use crate::craft::armor::ArmorSlot;
use crate::craft::gun::GunKind;
use crate::craft::matter::{Bag, Mineral, Stuff};
use crate::craft::pack::SlotEntry;
use crate::craft::stage::pack;
use crate::universe::BodyId;
use bevy::math::DVec3;

/// What the robot carried is in the cache, none is left in the pack, and a second fall adds to the
/// same cache.
#[test]
fn the_gear_waits_where_it_fell() {
    let mut carried = pack();
    let mass = carried.mass();
    let mut left = Left::default();
    leave(
        &mut left,
        &mut carried,
        (BodyId::default(), DVec3::new(1.0, 2.0, 3.0)),
    );
    let cache = left.0.clone().expect("a cache");
    assert_eq!(carried, Pack::default());
    assert!((cache.pack.mass() - mass).abs() < 1e-4);
    assert_eq!(cache.at, [1.0, 2.0, 3.0]);
    let mut more = pack();
    leave(&mut left, &mut more, (BodyId::default(), DVec3::ZERO));
    let kept = left.0.expect("still a cache");
    assert!((kept.pack.mass() - 2.0 * mass).abs() < 1e-3);
    assert_eq!(kept.at, [1.0, 2.0, 3.0]);
}

/// A robot that fell with its kit wakes in a spare body still kitted: the kit waits in the cache,
/// and no second one is made.
#[test]
fn a_fall_gives_no_second_kit() {
    let universe = crate::universe::Universe::new(3);
    let planet = universe.planet(universe.home());
    let mut carried = Pack::default();
    assert_eq!(carried.equip(&planet.record), 2);
    let mut left = Left::default();
    leave(&mut left, &mut carried, (BodyId::default(), DVec3::ZERO));
    assert!(carried.kitted && carried.items.is_empty());
    assert_eq!(carried.equip(&planet.record), 0);
    assert_eq!(left.0.expect("a cache").pack.items.len(), 2);
}

/// Returns the staged pack with a pistol, a helmet that is worn and a satchel on the back.
fn geared() -> Pack {
    let mut pack = pack();
    pack.keep_gun(GunKind::FlintlockPistol, Mineral::Flint)
        .expect("a slot for the pistol");
    let helmet = pack
        .add_armor(ArmorSlot::Head, Mineral::Flint, false)
        .expect("a slot for the helmet");
    let slot = |pack: &Pack, entry: SlotEntry| pack.grid.iter().position(|s| *s == Some(entry));
    let at = slot(&pack, SlotEntry::Armor(helmet)).expect("the helmet lies in a slot");
    assert!(pack.equip_armor_from_slot(at));
    let satchel = Stuff::Backpack(Bag::Satchel);
    assert_eq!(pack.add_stack(satchel, Bag::Satchel.material(), 1), 1);
    let at = (0..pack.capacity()).find(|at| pack.backpack_at(*at).is_some());
    pack.wear_backpack(at.expect("the satchel lies in a slot"))
        .expect("the satchel is put on");
    pack
}

/// A fall takes the firearm, the worn armour and the worn backpack into the cache with the rest,
/// and the cache gives them back: the helmet is worn again, the satchel is on the back, and
/// nothing is left behind. The fall and the return each have a toast whose title fits one line.
#[test]
fn guns_armour_and_the_backpack_wait_in_the_cache_and_come_back() {
    let mut carried = geared();
    let mass = carried.mass();
    let mut left = Left::default();
    leave(&mut left, &mut carried, (BodyId::default(), DVec3::ZERO));
    assert!(carried.bare() && carried.equipped == [None; 4]);
    let cache = left.0.expect("a cache");
    assert_eq!(cache.pack.guns.len(), 1);
    assert!(cache.pack.equipped_armor(ArmorSlot::Head).is_some());
    assert_eq!(cache.pack.backpack, Some(Bag::Satchel));
    assert!((cache.pack.mass() - mass).abs() < 1e-3);
    let (back, rest) = regain(&carried, &cache);
    let back = back.expect("the gear came back");
    assert_eq!(rest, None);
    assert_eq!(back.guns.len(), 1);
    assert!(back.equipped_armor(ArmorSlot::Head).is_some());
    assert_eq!(back.backpack, Some(Bag::Satchel));
    assert!((back.mass() - mass).abs() < 1e-3);
    for toast in [fallen(true), fallen(false), regained(true), regained(false)] {
        assert!(toast.title.chars().count() <= 28, "{}", toast.title);
    }
    assert!(fallen(true).detail.is_some() && fallen(false).detail.is_none());
}

/// A pack with no free slot takes nothing it has no room for: the firearm stays in the cache,
/// which waits on, and a robot that carried nothing leaves no cache at all.
#[test]
fn what_does_not_fit_stays_in_the_cache() {
    let mut carried = Pack::default();
    carried.keep_gun(GunKind::FlintlockPistol, Mineral::Flint);
    let mut left = Left::default();
    leave(&mut left, &mut carried, (BodyId::default(), DVec3::ZERO));
    let cache = left.0.take().expect("a cache");
    let mut full = Pack::default();
    while full
        .keep_gun(GunKind::FlintlockPistol, Mineral::Flint)
        .is_some()
    {}
    let (back, rest) = regain(&full, &cache);
    assert_eq!(back, None);
    assert_eq!(rest.expect("the cache waits on").pack.guns.len(), 1);
    leave(
        &mut left,
        &mut Pack::default(),
        (BodyId::default(), DVec3::ZERO),
    );
    assert_eq!(left.0, None);
}

/// A cache left before 0.18 could hold tools that no slot named, beside a full grid. They come
/// back with the rest, and the cache is gone.
#[test]
fn tools_no_slot_names_come_back() {
    let universe = crate::universe::Universe::new(3);
    let planet = universe.planet(universe.home());
    let mut old = Pack::default();
    assert_eq!(old.equip(&planet.record), 2);
    let flint = SlotEntry::Stack {
        stuff: Stuff::Mineral(Mineral::Flint),
        material: Mineral::Flint.material(),
        count: 1,
    };
    old.grid.fill(Some(flint));
    let cache = Cache {
        body: BodyId::default(),
        at: [0.0; 3],
        pack: old,
    };
    let (back, rest) = regain(&Pack::default(), &cache);
    let back = back.expect("the gear came back");
    assert_eq!((back.items.len(), rest), (2, None));
    assert_eq!(back.count_of(&Stuff::Mineral(Mineral::Flint)), 30);
}
