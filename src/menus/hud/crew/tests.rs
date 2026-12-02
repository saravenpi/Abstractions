//! Tests of the two seats on the prompt line: the seat boarding gives is named, the key that
//! takes the pilot seat is shown, and a full ship says so.

use bevy::prelude::KeyCode;

use super::{FULL, named};
use crate::menus::hud::prompt::{State, choose, offered};
use crate::player::{Offer, Verb};
use crate::settings::Keymap;

/// Returns the offer of `verb` on `thing`, with no mass.
fn offer(verb: Verb, thing: &'static str) -> Offer {
    Offer {
        verb,
        thing,
        grams: None,
    }
}

/// In a session boarding names the seat it gives, on the board key; out of one, where the only
/// seat taken is the pilot seat, it stays "Board". Taking the pilot seat is on the warp key.
#[test]
fn boarding_names_the_seat() {
    let mut keys = Keymap::default();
    (keys.ship.board, keys.ship.warp) = (KeyCode::KeyT, KeyCode::KeyU);
    let said = |verb, thing| offered(offer(verb, thing), &keys);
    let row = |key, words: &str| (key, words.to_string());
    assert_eq!(said(Verb::Board, ""), row(KeyCode::KeyT, "Board"));
    assert_eq!(
        said(Verb::Board, "pilot"),
        row(KeyCode::KeyT, "Board as pilot")
    );
    assert_eq!(
        said(Verb::Board, "passenger"),
        row(KeyCode::KeyT, "Board as passenger")
    );
    assert_eq!(
        said(Verb::Helm, ""),
        row(KeyCode::KeyU, "Take the pilot seat")
    );
}

/// A passenger of a landed ship whose pilot left reads how to leave and the key that takes the
/// pilot seat on one row; any other row is shown as it is.
#[test]
fn leaving_shows_the_key_of_the_pilot_seat() {
    let keys = Keymap::default();
    let label = || "J".to_string();
    let leave = offer(Verb::Leave, "helm");
    let (key, words) = named(leave, offered(leave, &keys), label);
    assert_eq!(key, keys.ship.board);
    assert_eq!(words, "Leave the ship, J takes the pilot seat");
    let plain = offer(Verb::Leave, "");
    let row = offered(plain, &keys);
    assert_eq!(named(plain, row.clone(), label), row);
}

/// The sentence of a full ship is a block: it has no key and takes the line.
#[test]
fn a_full_ship_says_so_in_words() {
    let state = State {
        block: Some(FULL.to_string()),
        ..State::default()
    };
    assert_eq!(
        choose(&state),
        Some((None, "Both seats are taken.".to_string()))
    );
}
