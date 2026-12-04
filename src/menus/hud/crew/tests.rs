//! Tests of the two seats on the prompt line: the seat boarding gives is named, the key that
//! takes the pilot seat is a hint of its own beside the hint of leaving, and a full ship says so.

use bevy::prelude::{KeyCode, MouseButton};

use super::FULL;
use crate::menus::hud::prompt::{Cue, State, beside, choose, offered, other};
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

/// In a session boarding names the seat it gives, on the right mouse button as every use on foot;
/// out of one, where the only seat taken is the pilot seat, it stays "Board". Taking the pilot
/// seat is on the warp key.
#[test]
fn boarding_names_the_seat() {
    let mut keys = Keymap::default();
    keys.ship.warp = KeyCode::KeyU;
    let said = |verb, thing| offered(offer(verb, thing), &keys);
    let row = |cue: Cue, words: &str| (cue, words.to_string());
    let right = Cue::Mouse(MouseButton::Right);
    assert_eq!(said(Verb::Board, ""), row(right, "Board"));
    assert_eq!(said(Verb::Board, "pilot"), row(right, "Board as pilot"));
    assert_eq!(
        said(Verb::Board, "passenger"),
        row(right, "Board as passenger")
    );
    assert_eq!(
        said(Verb::Helm, ""),
        row(Cue::Key(KeyCode::KeyU), "Take the pilot seat")
    );
}

/// A passenger of a landed ship whose pilot left reads two hints side by side: leaving on the
/// right mouse button, and taking the pilot seat on the key bound to it, with no key typed in the
/// words. Leaving any other ship is one hint.
#[test]
fn leaving_shows_the_pilot_seat_as_a_second_hint() {
    let mut keys = Keymap::default();
    keys.ship.warp = KeyCode::KeyU;
    let leave = offer(Verb::Leave, "helm");
    let right = (Cue::Mouse(MouseButton::Right), "Leave the ship".to_string());
    assert_eq!(offered(leave, &keys), right);
    let seat = other(leave, &keys);
    let pilot = (Cue::Key(KeyCode::KeyU), "Take the pilot seat".to_string());
    assert_eq!(seat, Some(pilot));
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
