//! The keys of play that no setting moves, each with what it does: the hotbar digits, the two
//! gun keys, F5 for the view and the key that hides the interface. A rebindable action put on one of them
//! is a key conflict, and the reference and the pause page list them.

use bevy::prelude::KeyCode;

use super::binds::Bind;
use crate::craft::gun::reload::{LOAD_KEY, RELOAD_KEY};
use crate::craft::wield::KEYS;
use crate::screens::HIDE_KEY;
use crate::settings::Keymap;
use crate::ui::{KeyLine, KeySlot};
use crate::view::tune::VIEW_KEY;

/// The keys on foot that no setting moves, each with what it does.
pub const FOOT_KEYS: [(&[KeyCode], &str); 4] = [
    (&KEYS, "Hold a hotbar slot"),
    (&[RELOAD_KEY], "Reload the gun"),
    (&[LOAD_KEY], "Next kind of round"),
    (&[VIEW_KEY], "Switch view"),
];

/// The key that hides the interface, on foot and in the ship.
pub const HIDE: (&[KeyCode], &str) = (&[HIDE_KEY], "Hide interface");

/// Returns the line that names `keys`: the key alone, or the first and the last of a row of them,
/// "1 to 6", as the layout of the player prints them.
pub fn named(keys: &'static [KeyCode]) -> KeyLine {
    match keys {
        [one] => KeyLine::from(*one),
        [first, .., last] => {
            KeyLine::new("{} to {}", [KeySlot::Fixed(*first), KeySlot::Fixed(*last)])
        }
        [] => KeyLine::from(""),
    }
}

/// Returns the fixed keys used with `bind`: those on foot and the one that hides the interface for
/// an action on foot, that one alone for an action of the ship.
fn fixed_for(bind: Bind) -> impl Iterator<Item = (&'static [KeyCode], &'static str)> {
    let foot = Bind::FOOT.contains(&bind);
    FOOT_KEYS.into_iter().filter(move |_| foot).chain([HIDE])
}

/// Returns every rebindable action under `keys` whose key is one that no setting moves, with what
/// that key does, each action once.
pub fn clashes(keys: &Keymap) -> Vec<(Bind, &'static str)> {
    let ship_only = Bind::SHIP
        .into_iter()
        .filter(|bind| !Bind::FOOT.contains(bind));
    Bind::FOOT
        .into_iter()
        .chain(ship_only)
        .flat_map(|bind| {
            let key = bind.key(keys);
            fixed_for(bind)
                .filter(move |(fixed, _)| fixed.contains(&key))
                .map(move |(_, does)| (bind, does))
        })
        .collect()
}

/// Returns the key bound to jumping.
fn jump(keys: &Keymap) -> KeyCode {
    keys.jump
}

/// Returns the key bound to sprinting.
fn sprint(keys: &Keymap) -> KeyCode {
    keys.sprint
}

/// Returns the key bound to dropping.
fn drop_key(keys: &Keymap) -> KeyCode {
    keys.drop
}

/// One line of [`FOOT_HELD`]: the words of its keys, the binding it reads, and what it does.
pub type Held = (&'static str, fn(&Keymap) -> KeyCode, &'static str);

/// What a bound key on foot does besides its own action, in the air, in a fall or with a key
/// held: the words of its keys with a `{}` for the bound one, the binding it reads, and what it
/// does.
pub const FOOT_HELD: [Held; 4] = [
    ("{}", jump, "In the air: open or fold wings"),
    ("{}", sprint, "In a fall: boots brake"),
    ("{}", sprint, "Wings out: boost"),
    ("Ctrl + {}", drop_key, "Drop the stack"),
];

/// Returns true when `first` and `second` are never used at the same moment: a turn key of the
/// wingsuit acts only in the air with the wings spread, the pack and the drop only out of it.
pub(super) fn apart(first: Bind, second: Bind) -> bool {
    let turn = |bind| matches!(bind, Bind::YawLeft | Bind::YawRight);
    let ground = |bind| matches!(bind, Bind::Pack | Bind::Drop);
    (turn(first) && ground(second)) || (ground(first) && turn(second))
}
