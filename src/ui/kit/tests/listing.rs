//! Tests of the list and the detail panel of the kit: what a search answers, how a name is cut
//! to its row, how the keys step through a list, and which offer is filled.

use crate::ui::{Icon, KeyLine, Offer, clipped, filled_offer, matches, name_room, pick_step};

/// Every word of a search is looked for in the name, whatever the case, and an empty search
/// answers every name.
#[test]
fn a_search_answers_every_word() {
    assert!(matches("Stone pickaxe", ""));
    assert!(matches("Stone pickaxe", "pick"));
    assert!(matches("Stone pickaxe", "PICK stone"));
    assert!(!matches("Stone pickaxe", "pick flint"));
    assert!(matches("Flint knife", "  knife  "));
}

/// A name that fits is kept whole; a longer one ends in an ellipsis at its room.
#[test]
fn a_long_name_ends_in_an_ellipsis() {
    assert_eq!(clipped("Basalt", 10), "Basalt");
    assert_eq!(clipped("Fire-hardened spear", 8), "Fire-ha\u{2026}");
    assert_eq!(clipped("Long name", 0), "\u{2026}");
    assert!(name_room(304.0, 6) > name_room(304.0, 12));
    assert_eq!(name_room(10.0, 4), 0);
}

/// A step is held at the ends of the list; from nothing, down takes the first and up the last.
#[test]
fn the_keys_step_through_a_list() {
    let list = [3, 5, 8];
    assert_eq!(pick_step(&list, Some(5), 1), Some(8));
    assert_eq!(pick_step(&list, Some(8), 1), Some(8));
    assert_eq!(pick_step(&list, Some(3), -4), Some(3));
    assert_eq!(pick_step(&list, None, 1), Some(3));
    assert_eq!(pick_step(&list, None, -1), Some(8));
    assert_eq!(pick_step(&list, Some(4), 1), Some(3));
    assert_eq!(pick_step::<u8>(&[], None, 1), None);
}

/// The filled offer is the first one that works.
#[test]
fn the_first_working_offer_is_filled() {
    let offer = |enabled| Offer {
        icon: Some(Icon::Plus),
        words: "Make",
        key: Some(KeyLine::from("Enter")),
        enabled,
    };
    assert_eq!(filled_offer(&[offer(false), offer(true)]), Some(1));
    assert_eq!(filled_offer(&[offer(false)]), None);
}
