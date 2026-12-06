//! The words of the prompt line: everything that can claim it, the one row it shows, and the key
//! or mouse button and words of each action done to what the robot looks at or stands by. The
//! right mouse button uses what is aimed at, and steps out of a landed ship, and the left one held
//! breaks, as in Minecraft.
//! One thing gives two hints side by side, each with its own cue: a passenger of a landed ship
//! leaves it or takes its empty pilot seat. In the cockpit the pack key opens the hold, named
//! when the line has room for it. A chest that opens names no second click to break
//! it: the left button breaks everything, and a click is not a key to learn.

use bevy::prelude::*;

use super::cue::Cue;
use crate::craft::gun::reload::{RELOAD_KEY, find_round};
use crate::craft::pack::Pack;
use crate::player::{Offer, PRIMARY, SECONDARY, Verb};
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
    /// The action a key or a mouse button does right now: its cue and its words.
    pub act: Option<(Cue, String)>,
    /// The other action of the thing `act` acts on: its cue and its words.
    pub also: Option<(Cue, String)>,
    /// A sentence with no key that tells a state, not a warning, shown when nothing else is.
    pub note: Option<String>,
}

/// Share of a full gun at or under which the prompt offers to reload it.
const LOW: f32 = 0.25;

/// Returns what the prompt says of the held gun of `pack`: "Reload" on its key while the gun is
/// empty or low and the pack holds a round for it, or, empty with no round, a sentence that says
/// so. Nothing for a gun loaded enough, or with no gun held.
pub fn gun_line(pack: &Pack) -> (Option<(Cue, String)>, Option<String>) {
    let Some(gun) = pack.held_gun() else {
        return (None, None);
    };
    let stats = gun.kind.stats();
    let low =
        gun.loaded < stats.capacity && f32::from(gun.loaded) <= LOW * f32::from(stats.capacity);
    let held = find_round(pack, stats.ammo, (gun.pick, gun.ammo)).is_some();
    match (low, held, gun.loaded == 0) {
        (true, true, _) => (Some((Cue::Key(RELOAD_KEY), "Reload".to_string())), None),
        (_, false, true) => (None, Some("No rounds for this gun".to_string())),
        _ => (None, None),
    }
}

/// Returns the one row the line shows: its cue, if it has one, and its words. A block beats a
/// running course, which beats a course ready to go, which beats the action of a key, which beats
/// a note.
pub fn choose(state: &State) -> Option<(Option<Cue>, String)> {
    let key = |(key, words): &(KeyCode, String)| (Some(Cue::Key(*key)), words.clone());
    let act = |(cue, words): &(Cue, String)| (Some(*cue), words.clone());
    let said = |sentence: &String| (None, sentence.clone());
    state
        .block
        .as_ref()
        .map(said)
        .or_else(|| state.running.as_ref().map(key))
        .or_else(|| state.ready.as_ref().map(key))
        .or_else(|| state.act.as_ref().map(act))
        .or_else(|| state.note.as_ref().map(said))
}

/// Returns the second hint of the row, shown beside the first: the other action of the thing,
/// with its cue. It shows only while the action of a key holds the line.
pub fn beside(state: &State) -> Option<(Cue, String)> {
    let taken = state.block.is_some() || state.running.is_some() || state.ready.is_some();
    state.also.clone().filter(|_| !taken && state.act.is_some())
}

/// Returns the cue that does the action of `offer` under the bindings `keys`, and the words that
/// name it and what it acts on: the right mouse button uses and leaves the ship, the left one held
/// breaks, and taking the pilot seat and mending keep their keys.
pub fn offered(offer: Offer, keys: &Keymap) -> (Cue, String) {
    let (thing, weight) = (offer.thing, offer.weight());
    let words = match offer.verb {
        Verb::Pull => format!("Pull out the {thing}"),
        Verb::Carve => format!("Cut the {thing}{weight}"),
        Verb::Take => format!("Take the {thing}{weight}"),
        Verb::Door | Verb::Repair => thing.to_string(),
        Verb::Open => format!("Open {thing}"),
        Verb::Board if thing.is_empty() => "Board".to_string(),
        Verb::Board => format!("Board as {thing}"),
        Verb::Leave => "Leave the ship".to_string(),
        Verb::Helm => return (Cue::Key(keys.ship.warp), "Take the pilot seat".to_string()),
        Verb::Stone => return (Cue::Mouse(PRIMARY), broken(thing, offer.down)),
        Verb::Mend => {
            return (
                Cue::Key(keys.mend),
                format!("Mend the {}", thing.to_lowercase()),
            );
        }
    };
    (Cue::Mouse(SECONDARY), words)
}

/// Returns the words of breaking `thing`, ground dug `down` centimetres deep. Ground named by a stone is
/// a vein of it laid bare: "Dig ground, 1.2 m down: copper vein".
fn broken(thing: &str, down: Option<u32>) -> String {
    match thing {
        "tree" => "Chop tree".to_string(),
        "ground" => ground(down),
        "chest" | "torch" | "workbench" => format!("Break {thing}"),
        vein if down.is_some() => format!("{}: {vein} vein", ground(down)),
        _ => "Break off stone".to_string(),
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

/// What the line says the pack key does in the cockpit.
pub const OPEN_HOLD: &str = "Open the hold";

/// Adds the hint of opening the hold on `key` to `state` for a player seated in a ship with a
/// hold: the action of the line when it has none, else beside it when that has no other action.
pub fn with_hold(state: &mut State, key: Option<KeyCode>) {
    let Some(key) = key else {
        return;
    };
    let hint = Some((Cue::Key(key), OPEN_HOLD.to_string()));
    match (state.act.is_none(), state.also.is_none()) {
        (true, _) => state.act = hint,
        (false, true) => state.also = hint,
        (false, false) => {}
    }
}

/// Returns the other action of what `offer` acts on, with its key under the bindings `keys`, or
/// nothing. Only a passenger who may leave a landed ship whose pilot seat is empty has one: take
/// that seat, on the key that takes it. Breaking with the left button is never named twice.
pub fn other(offer: Offer, keys: &Keymap) -> Option<(Cue, String)> {
    match (offer.verb, offer.thing) {
        (Verb::Leave, "helm") => {
            Some((Cue::Key(keys.ship.warp), "Take the pilot seat".to_string()))
        }
        _ => None,
    }
}
