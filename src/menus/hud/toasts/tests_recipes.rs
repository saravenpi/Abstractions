//! Tests of the toasts of the recipe book: a first craft is rare and says what the recipe is
//! for, new recipes are named, a pick-up says how far it got the tracked recipe, and the ready
//! toast says where to make it.

use bevy::prelude::KeyCode;

use super::recipes::{detailed, learnt_toast, ready_toast};
use super::words::bench;
use crate::craft::Pack;
use crate::craft::matter::{Mineral, Stuff};
use crate::settings::KeyLabels;
use crate::ui::{Icon, Toast, Weight};

/// The first craft of a recipe is a great toast named after it, its summary as the detail; a
/// later craft stays a good one.
#[test]
fn a_first_craft_is_great_and_says_what_it_opens() {
    let note = "First Copper pickaxe. Tier 2. Breaks siderite, the meteoric iron buried 2 m down.";
    let first = bench(note).expect("a first craft is told");
    assert_eq!(first.weight, Weight::Great);
    assert_eq!(first.title, "First Copper pickaxe");
    let detail = "Tier 2. Breaks siderite, the meteoric iron buried 2 m down.";
    assert_eq!(first.detail.as_deref(), Some(detail));
    assert_eq!(
        bench("Made 1 Copper pickaxe.").expect("made").weight,
        Weight::Good
    );
}

/// One new recipe is named in the title; several are counted and named in the detail. Both are
/// good news, with the sound of one.
#[test]
fn new_recipes_are_named() {
    assert_eq!(learnt_toast(&[]), None);
    let one = learnt_toast(&["Copper pickaxe"]).expect("one");
    assert_eq!(one.title, "New recipe: Copper pickaxe");
    let two = learnt_toast(&["Copper pickaxe", "Storage Chest"]).expect("two");
    assert_eq!(two.title, "2 new recipes");
    assert_eq!(two.detail.as_deref(), Some("Copper pickaxe, Storage Chest"));
    assert_eq!((one.weight, two.weight), (Weight::Good, Weight::Good));
}

/// A pick-up of copper while the copper pickaxe is tracked says how far it got; one of wood
/// the recipe does not need, or with nothing tracked, stays as it was.
#[test]
fn a_pickup_says_how_far_the_tracked_recipe_got() {
    let mut pack = Pack::default();
    pack.add_stack(
        Stuff::Mineral(Mineral::Copper),
        Mineral::Copper.material(),
        2,
    );
    let gained = Toast::note(Icon::Pack, "Copper +0.4 kg");
    assert_eq!(detailed(gained.clone(), &pack), gained);
    pack.book.track("pickaxe_copper");
    let told = detailed(gained.clone(), &pack);
    assert_eq!(told.detail.as_deref(), Some("2 of 3 for Copper pickaxe"));
    let log = Toast::note(Icon::Pack, "Log +1.2 kg");
    assert_eq!(detailed(log.clone(), &pack), log);
}

/// The ready toast names the recipe and where it is made: a workbench, or by hand with the key
/// that opens the pack.
#[test]
fn the_ready_toast_says_where_to_make_it() {
    let labels = KeyLabels::default();
    let mut pack = Pack::default();
    assert_eq!(ready_toast(&pack, &labels, KeyCode::KeyI), None);
    pack.book.track("pickaxe_copper");
    let bench_made = ready_toast(&pack, &labels, KeyCode::KeyI).expect("tracked");
    assert_eq!(bench_made.title, "Copper pickaxe is ready");
    assert_eq!(bench_made.detail.as_deref(), Some("Make it at a workbench"));
    pack.book.track("torch");
    let by_hand = ready_toast(&pack, &labels, KeyCode::KeyI).expect("tracked");
    let words = by_hand.detail.expect("where");
    assert!(words.starts_with("Make it by hand: press "), "{words}");
    assert!(
        words.ends_with(", then Tab to Craft") && !words.contains("{}"),
        "{words}"
    );
}
