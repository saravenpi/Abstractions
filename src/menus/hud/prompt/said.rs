//! The words of the prompt line: everything that can claim it, the one row it shows, and the key
//! and words of each action a key does to what the robot looks at or stands by. A thing with two
//! actions gives two hints side by side, each with its own key: a chest opens and breaks, and a
//! passenger of a landed ship leaves it or takes its empty pilot seat.

use bevy::prelude::*;

use crate::craft::gun::reload::{RELOAD_KEY, find_round};
use crate::craft::pack::{PICK_KEY, Pack};
use crate::player::{Offer, Verb};
use crate::settings::Keymap;
use crate::ui::units::fixed;

/// Everything that can claim the prompt line, one field per priority.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct State {
    /// A warning or block sentence, with no key.
    pub block: Option<String>,
    /// A course that runs: its key and what it is doing.
    pub running: Option<(KeyCode, String)>,
    /// A course ready to go: its key and what it will do.
    pub ready: Option<(KeyCode, String)>,
    /// The action a key does right now: its key and its words.
    pub act: Option<(KeyCode, String)>,
    /// The other action of the thing `act` acts on: its key and its words.
    pub also: Option<(KeyCode, String)>,
    /// A sentence with no key that tells a state, not a warning, shown when nothing else is.
    pub note: Option<String>,
}

/// Share of a full gun at or under which the prompt offers to reload it.
const LOW: f32 = 0.25;

/// Returns what the prompt says of the held gun of `pack`: "Reload" on its key while the gun is
/// empty or low and the pack holds a round for it, or, empty with no round, a sentence that says
/// so. Nothing for a gun loaded enough, or with no gun held.
pub fn gun_line(pack: &Pack) -> (Option<(KeyCode, String)>, Option<String>) {
    let Some(gun) = pack.held_gun() else {
        return (None, None);
    };
    let stats = gun.kind.stats();
    let low =
        gun.loaded < stats.capacity && f32::from(gun.loaded) <= LOW * f32::from(stats.capacity);
    let held = find_round(pack, stats.ammo, (gun.pick, gun.ammo)).is_some();
    match (low, held, gun.loaded == 0) {
        (true, true, _) => (Some((RELOAD_KEY, "Reload".to_string())), None),
        (_, false, true) => (None, Some("No rounds for this gun".to_string())),
        _ => (None, None),
    }
}

/// Returns the one row the line shows: its key, if it has one, and its words. A block beats a
/// running course, which beats a course ready to go, which beats the action of a key, which beats
/// a note.
pub fn choose(state: &State) -> Option<(Option<KeyCode>, String)> {
    let key = |(key, words): &(KeyCode, String)| (Some(*key), words.clone());
    let said = |sentence: &String| (None, sentence.clone());
    state
        .block
        .as_ref()
        .map(said)
        .or_else(|| state.running.as_ref().map(key))
        .or_else(|| state.ready.as_ref().map(key))
        .or_else(|| state.act.as_ref().map(key))
        .or_else(|| state.note.as_ref().map(said))
}

/// Returns the second hint of the row, shown beside the first: the other action of the thing,
/// with its key. It shows only while the action of a key holds the line.
pub fn beside(state: &State) -> Option<(KeyCode, String)> {
    let taken = state.block.is_some() || state.running.is_some() || state.ready.is_some();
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
        Verb::Door | Verb::Repair => (keys.ship.board, thing.to_string()),
        Verb::Open => (keys.ship.board, format!("Open {thing}")),
        Verb::Board if thing.is_empty() => (keys.ship.board, "Board".to_string()),
        Verb::Board => (keys.ship.board, format!("Board as {thing}")),
        Verb::Leave => (keys.ship.board, "Leave the ship".to_string()),
        Verb::Helm => (keys.ship.warp, "Take the pilot seat".to_string()),
        Verb::Stone => (
            PICK_KEY,
            match thing {
                "tree" => "Chop tree".to_string(),
                "ground" => ground(offer.down),
                "chest" | "torch" | "workbench" => format!("Break {thing}"),
                _ => "Break off stone".to_string(),
            },
        ),
        Verb::Mend => (keys.mend, format!("Mend the {}", thing.to_lowercase())),
    }
}

/// Least depth the prompt names, in centimetres: a shallower scrape reads as untouched ground.
const NAMED_DEPTH: u32 = 5;

/// Returns the words of a dig into ground dug `down` centimetres deep: "Dig ground, 0.4 m down",
/// or "Dig ground" while it is untouched.
pub fn ground(down: Option<u32>) -> String {
    match down.filter(|cm| *cm >= NAMED_DEPTH) {
        Some(cm) => format!("Dig ground, {} m down", fixed(f64::from(cm) / 100.0, 1)),
        None => "Dig ground".to_string(),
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
