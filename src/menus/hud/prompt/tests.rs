//! Tests of the two hints of the prompt line: a thing with two actions names each with its own
//! key, and no key is typed in the words.

use bevy::prelude::KeyCode;

use super::{offered, other};
use crate::player::{Offer, Verb};
use crate::settings::Keymap;

/// A thing with two actions gives two hints, each with its own key and no key typed in the
/// words: a chest and a workbench open on the interact key and break on the pick key. The
/// workshop of the ship only opens, and a thing with one action has no second hint.
#[test]
fn a_chest_gives_two_hints() {
    let mut keys = Keymap::default();
    keys.ship.board = KeyCode::KeyT;
    let open = |thing| Offer {
        verb: Verb::Open,
        thing,
        grams: None,
    };
    let row = |key, words: &str| (key, words.to_string());
    for (thing, words) in [("chest", "Open chest"), ("workbench", "Open workbench")] {
        assert_eq!(offered(open(thing), &keys), row(KeyCode::KeyT, words));
        let second = other(open(thing), &keys);
        assert_eq!(second, Some(row(KeyCode::KeyH, "Break")), "{thing}");
    }
    let shop = open("workshop");
    assert_eq!(offered(shop, &keys), row(KeyCode::KeyT, "Open workshop"));
    assert_eq!(other(shop, &keys), None);
    let take = Offer {
        verb: Verb::Take,
        ..shop
    };
    assert_eq!(other(take, &keys), None);
}
