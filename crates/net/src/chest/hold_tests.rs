//! Tests of ship holds as props: their slot layout, their validation and their round trip
//! through postcard and TOML with an item in their last mount slot.

use super::tests::item;
use super::{
    CHEST_SLOTS, Chests, HOLD_CARGO, HOLD_MOUNTS, HOLD_SLOTS, ITEM_STACK, PlaceableKind,
    PlacedProp, slots_of, valid_prop,
};
use crate::ids::BodyId;
use crate::wire::{decode, encode};

/// Returns a placed hold with a stack in its last mount slot.
fn stocked() -> PlacedProp {
    let mut chests = Chests::default();
    let mut hold = chests
        .place(BodyId::default(), [0.0, 1.0, 0.0], 0.0, PlaceableKind::Hold)
        .expect("a hold places");
    hold.slots[HOLD_SLOTS - 1] = Some(item(ITEM_STACK, 1, 7));
    hold
}

/// A hold has its cargo then one slot per mount point, and validates with that many slots only.
#[test]
fn hold_has_cargo_then_mounts() {
    assert_eq!(HOLD_SLOTS, HOLD_CARGO + HOLD_MOUNTS);
    assert_eq!(slots_of(PlaceableKind::Hold), HOLD_SLOTS);
    assert_eq!(slots_of(PlaceableKind::Chest), CHEST_SLOTS);
    let hold = stocked();
    assert_eq!(hold.slots.len(), HOLD_SLOTS);
    assert!(valid_prop(&hold));
    let short = PlacedProp {
        slots: vec![None; CHEST_SLOTS],
        ..hold
    };
    assert!(!valid_prop(&short));
}

/// A hold keeps every slot, the last mount slot included, through postcard.
#[test]
fn hold_round_trips_postcard() {
    let hold = stocked();
    let bytes = encode(&hold).expect("encodes");
    let back: PlacedProp = decode(&bytes, bytes.len())
        .expect("decodes")
        .expect("whole")
        .0;
    assert_eq!(back, hold);
}

/// A hold keeps every slot, the last mount slot included, through TOML.
#[test]
fn hold_round_trips_toml() {
    let chests = Chests::new(vec![stocked()]);
    let text = toml::to_string(&chests).expect("writes");
    let back: Chests = toml::from_str(&text).expect("reads");
    assert_eq!(back, chests);
}

/// A chest that arrives with the slots of a hold reads back whole and fails validation.
#[test]
fn chest_with_hold_slots_is_refused() {
    let mut chest = stocked();
    chest.kind = PlaceableKind::Chest;
    let bytes = encode(&chest).expect("encodes");
    let back: PlacedProp = decode(&bytes, bytes.len())
        .expect("decodes")
        .expect("whole")
        .0;
    assert_eq!(back.slots.len(), HOLD_SLOTS);
    assert!(!valid_prop(&back));
}
