//! The words of the prompt line: everything that can claim it, the one row it shows, and the key
//! and words of each action a key does to what the robot looks at or stands by. A thing with two
//! actions gives two hints side by side, each with its own key: a chest opens and breaks, and a
//! passenger of a landed ship leaves it or takes its empty pilot seat.

use bevy::prelude::*;

use crate::craft::pack::PICK_KEY;
use crate::player::{Offer, Verb};
use crate::settings::Keymap;

/// Everything that can claim the prompt line, one field per priority.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct State {
    /// A warning or block sentence, with no key.
    pub block: Option<String>,
    /// What the robot just picked up, with the key that picked it.
    pub notice: Option<(KeyCode, String)>,
    /// A course that runs: its key and what it is doing.
    pub running: Option<(KeyCode, String)>,
    /// A course ready to go: its key and what it will do.
    pub ready: Option<(KeyCode, String)>,
    /// The action a key does right now: its key and its words.
    pub act: Option<(KeyCode, String)>,
    /// The other action of the thing `act` acts on: its key and its words.
    pub also: Option<(KeyCode, String)>,
}

/// Returns the one row the line shows: its key, if it has one, and its words. A block beats the
/// notice of what was just picked up, which beats a running course, which beats a course ready to
/// go, which beats the action of a key.
pub fn choose(state: &State) -> Option<(Option<KeyCode>, String)> {
    let key = |(key, words): &(KeyCode, String)| (Some(*key), words.clone());
    state
        .block
        .as_ref()
        .map(|sentence| (None, sentence.clone()))
        .or_else(|| state.notice.as_ref().map(key))
        .or_else(|| state.running.as_ref().map(key))
        .or_else(|| state.ready.as_ref().map(key))
        .or_else(|| state.act.as_ref().map(key))
}

/// Returns the second hint of the row, shown beside the first: the other action of the thing,
/// with its key. It shows only while the action of a key holds the line.
pub fn beside(state: &State) -> Option<(KeyCode, String)> {
    let taken = state.block.is_some()
        || state.notice.is_some()
        || state.running.is_some()
        || state.ready.is_some();
    state.also.clone().filter(|_| !taken && state.act.is_some())
}

/// Returns the key that does the action of `offer` under the bindings `keys`, and the words that
/// name it and what it acts on.
pub fn offered(offer: Offer, keys: &Keymap) -> (KeyCode, String) {
    let (thing, weight) = (offer.thing, offer.weight());
    match offer.verb {
        Verb::Pull => (keys.ship.board, format!("Pull out the {thing}")),
        Verb::Carve => (keys.ship.board, format!("Cut the {thing}{weight}")),
        Verb::Take => (keys.ship.board, format!("Take the {thing}{weight}")),
        Verb::Open => (keys.ship.board, format!("Open {thing}")),
        Verb::Board if thing.is_empty() => (keys.ship.board, "Board".to_string()),
        Verb::Board => (keys.ship.board, format!("Board as {thing}")),
        Verb::Leave => (keys.ship.board, "Leave the ship".to_string()),
        Verb::Helm => (keys.ship.warp, "Take the pilot seat".to_string()),
        Verb::Stone => (
            PICK_KEY,
            match thing {
                "tree" => "Chop tree".to_string(),
                "ground" => "Dig ground".to_string(),
                "chest" | "torch" | "workbench" => format!("Break {thing}"),
                _ => "Break off stone".to_string(),
            },
        ),
        Verb::Mend => (keys.mend, format!("Mend the {}", thing.to_lowercase())),
    }
}

/// Returns the other action of what `offer` acts on, with its key under the bindings `keys`, or
/// nothing for a thing with one action. A chest or a workbench that opens also breaks, on the
/// pick key; the workshop of the ship does not. A passenger who may leave a landed ship whose
/// pilot seat is empty may also take that seat, on the key that takes it.
pub fn other(offer: Offer, keys: &Keymap) -> Option<(KeyCode, String)> {
    match (offer.verb, offer.thing) {
        (Verb::Open, "workshop") => None,
        (Verb::Open, _) => Some((PICK_KEY, "Break".to_string())),
        (Verb::Leave, "helm") => Some((keys.ship.warp, "Take the pilot seat".to_string())),
        _ => None,
    }
}
