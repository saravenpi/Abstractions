//! Tests of the keys that no setting rebinds: flying home has no key of its own, it is Fly home
//! on the map; the keys of play on foot count in the key conflicts; and the reference lists every
//! one of them, the gun keys and the mouse buttons of a gun included.

use bevy::prelude::KeyCode;

use super::binds::{Bind, conflicted};
use super::field::set_key;
use super::fixed::{FOOT_KEYS, clashes};
use super::hint::conflict_line;
use super::reference::SHIP_FIXED;
use crate::craft::gun::reload::{LOAD_KEY, RELOAD_KEY};
use crate::craft::wield::KEYS;
use crate::settings::{KeyLabels, Settings};

/// The controls page names no key to fly home in the ship: H has no action in play.
#[test]
fn no_key_flies_home() {
    assert!(
        SHIP_FIXED
            .iter()
            .all(|(key, action)| *key != "H" && !action.contains("home"))
    );
}

/// The default bindings sit on no fixed key: the wings left R to the reload of the held gun.
#[test]
fn default_bindings_leave_the_fixed_keys_free() {
    let keys = Settings::default().controls.keys;
    assert_eq!(clashes(&keys), Vec::new());
    assert_ne!(keys.wings, RELOAD_KEY);
    assert!(!conflicted(&keys, Bind::Wings));
}

/// An action put on a fixed key of foot play is a conflict, marked on its row and named on the
/// hint line; the same key on an action of the ship alone is not.
#[test]
fn the_conflict_check_sees_fixed_keys() {
    let mut s = Settings::default();
    set_key(&mut s, Bind::Mend, RELOAD_KEY);
    let keys = s.controls.keys;
    assert_eq!(clashes(&keys), vec![(Bind::Mend, "Reload the gun")]);
    assert!(conflicted(&keys, Bind::Mend));
    assert_eq!(
        conflict_line(&keys, &KeyLabels::default()),
        "\u{27E6}R\u{27E7} is kept for \"Reload the gun\" and bound to \"Mend a part\""
    );
    set_key(&mut s, Bind::Mend, KeyCode::KeyU);
    set_key(&mut s, Bind::Wings, KeyCode::Digit3);
    assert!(conflicted(&s.controls.keys, Bind::Wings));
    set_key(&mut s, Bind::Wings, KeyCode::KeyG);
    set_key(&mut s, Bind::Assist, LOAD_KEY);
    assert!(!conflicted(&s.controls.keys, Bind::Assist));
    set_key(&mut s, Bind::Assist, KeyCode::F1);
    assert!(conflicted(&s.controls.keys, Bind::Assist));
}

/// The reference lists the hotbar digits, reload and the next round, and says what the mouse
/// buttons do: fire and aim with a gun, and holding the left one breaks.
#[test]
fn the_reference_lists_every_fixed_key() {
    let listed: Vec<KeyCode> = FOOT_KEYS
        .iter()
        .flat_map(|(keys, _)| keys.iter().copied())
        .collect();
    for key in KEYS.into_iter().chain([RELOAD_KEY, LOAD_KEY]) {
        assert!(listed.contains(&key), "{key:?}");
    }
    let mouse = super::reference::FOOT_FIXED;
    assert!(
        mouse
            .iter()
            .any(|(key, does)| *key == "Left mouse" && does.contains("fire"))
    );
    assert!(
        mouse
            .iter()
            .any(|(key, does)| *key == "Right mouse" && does.contains("aim"))
    );
    assert!(
        mouse
            .iter()
            .any(|(key, does)| *key == "Hold Left mouse" && does.contains("Break"))
    );
}

/// The ship half of the reference names the right mouse button that leaves the landed ship, now
/// that no key does.
#[test]
fn the_ship_reference_leaves_on_the_right_mouse() {
    assert!(
        SHIP_FIXED
            .iter()
            .any(|(key, action)| *key == "Right mouse" && action.contains("Leave"))
    );
}
