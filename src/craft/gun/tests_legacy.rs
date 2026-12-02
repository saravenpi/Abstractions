//! Tests of reading guns that 0.13 wrote into chests and onto the ground: every codec that holds
//! gun bytes reads them as a gun loaded with plain rounds.

use abstractions_net::chest::{
    CHEST_ITEM_BYTES, ChestItem, Chests, ITEM_GUN, PlaceableKind as NetKind,
};
use abstractions_net::wire::{decode, encode};
use bevy::math::DVec3;

use super::legacy::{self, GunV13};
use super::{Gun, GunKind, Load};
use crate::craft::chest::codec;
use crate::craft::ground::{Thing, lying, thing};
use crate::craft::matter::Mineral;
use crate::craft::pack::{Pack, SlotEntry};
use crate::craft::stage::earth;
use crate::craft::ui::models::ItemPreview;
use crate::universe::BodyId;

/// Returns a loaded rifle as 0.13 kept it.
fn old() -> GunV13 {
    GunV13 {
        id: 9,
        kind: GunKind::MineralRifle,
        barrel: Mineral::Ironstone,
        loaded: 3,
        ammo: Some(Mineral::Flint),
        wear: 0.25,
    }
}

/// Returns the gun of today that [`old`] becomes, with the id `id`.
fn now(id: u32) -> Gun {
    Gun {
        id,
        ..Gun::from(old())
    }
}

/// Returns a chest item holding the 0.13 bytes of [`old`], as the 0.13 chest codec wrote it.
fn old_item() -> ChestItem {
    ChestItem {
        kind: ITEM_GUN,
        count: 1,
        data: encode(&old()).expect("encodes"),
    }
}

/// The bytes of a 0.13 gun do not read as a gun of today, and the legacy reader reads them.
#[test]
fn old_bytes_read_through_the_fallback() {
    let bytes = encode(&old()).expect("encodes");
    assert!(decode::<Gun>(&bytes, CHEST_ITEM_BYTES).is_err());
    let gun = legacy::read(&bytes, CHEST_ITEM_BYTES).expect("a gun");
    assert_eq!(gun, now(9));
    assert_eq!((gun.load, gun.pick), (Load::Plain, Load::Plain));
}

/// A gun of today reads as itself, its load and pick kept.
#[test]
fn new_bytes_keep_load_and_pick() {
    let gun = Gun {
        load: Load::Explosive,
        pick: Load::Poison,
        ..Gun::new(4, GunKind::Launcher, Mineral::Basalt)
    };
    let bytes = encode(&gun).expect("encodes");
    assert_eq!(legacy::read(&bytes, CHEST_ITEM_BYTES), Some(gun));
}

/// A 0.13 gun in a chest slot goes into the pack, spills as a ground thing and shows a preview.
#[test]
fn old_gun_in_a_chest_reads_everywhere() {
    let item = old_item();
    let mut pack = Pack::default();
    let entry = codec::decode_to_pack(&item, &mut pack).expect("into the pack");
    let SlotEntry::Gun(id) = entry else {
        panic!("not a gun: {entry:?}");
    };
    assert_eq!(pack.gun(id), Some(&now(id)));
    assert_eq!(codec::decode_to_thing(&item), Some(Thing::Gun(now(0))));
    assert!(matches!(
        codec::preview(&item),
        Some(ItemPreview::Gun(GunKind::MineralRifle, Mineral::Ironstone))
    ));
}

/// A 0.13 gun kept in a chest of the server's chest file comes back out of the file readable.
#[test]
fn old_gun_survives_the_chest_file() {
    let mut chests = Chests::default();
    let prop = chests
        .place(BodyId::default(), [0.0, 1.0, 0.0], 0.0, NetKind::Chest)
        .expect("placed");
    assert!(chests.set_slot(prop.id, 3, Some(old_item())));
    let file = encode(&chests).expect("encodes");
    let (back, _): (Chests, usize) = decode(&file, usize::MAX).expect("reads").expect("whole");
    let item = back.props[0].slots[3].clone().expect("kept");
    let mut pack = Pack::default();
    assert!(matches!(
        codec::decode_to_pack(&item, &mut pack),
        Some(SlotEntry::Gun(_))
    ));
}

/// A 0.13 gun lying on the ground is a gun again.
#[test]
fn old_gun_on_the_ground_reads() {
    let at = (BodyId::default(), DVec3::new(0.0, 6_400_000.0, 0.0));
    let mut record = lying(&Thing::Gun(now(0)), at, &earth(), 5.0).expect("a record");
    record.item = encode(&old()).expect("encodes");
    assert_eq!(thing(&record), Some(Thing::Gun(now(0))));
}
