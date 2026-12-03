//! Tests of the two seats on the prompt line: the seat boarding gives is named, the key that
//! takes the pilot seat is a hint of its own beside the hint of leaving, and a full ship says so.

use bevy::prelude::KeyCode;

use super::FULL;
use crate::menus::hud::prompt::{State, beside, choose, offered, other};
use crate::player::{Offer, Verb};
use crate::settings::Keymap;

/// Returns the offer of `verb` on `thing`, with no mass.
fn offer(verb: Verb, thing: &'static str) -> Offer {
    Offer {
        verb,
        thing,
        grams: None,
        down: None,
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

/// A passenger of a landed ship whose pilot left reads two hints side by side: leaving on the
/// board key, and taking the pilot seat on the key bound to it, with no key typed in the words.
/// Leaving any other ship is one hint.
#[test]
fn leaving_shows_the_pilot_seat_as_a_second_hint() {
    let mut keys = Keymap::default();
    (keys.ship.board, keys.ship.warp) = (KeyCode::KeyT, KeyCode::KeyU);
    let leave = offer(Verb::Leave, "helm");
    let row = |key, words: &str| (key, words.to_string());
    assert_eq!(offered(leave, &keys), row(KeyCode::KeyT, "Leave the ship"));
    let seat = other(leave, &keys);
    assert_eq!(seat, Some(row(KeyCode::KeyU, "Take the pilot seat")));
    let state = State {
        act: Some(offered(leave, &keys)),
        also: seat.clone(),
        ..State::default()
    };
    assert_eq!(beside(&state), seat);
    assert_eq!(other(offer(Verb::Leave, ""), &keys), None);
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
