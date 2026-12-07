//! Tests of old settings files: a `v0.20` default pack key on E that collides with steering
//! right migrates onto I and moves push-to-talk from I to H, while custom bindings stay untouched.

use bevy::prelude::KeyCode;

use super::{Keymap, Settings};

/// Returns the keys of a settings file whose key table holds `lines`.
fn read(lines: &str) -> Keymap {
    let file = format!("[controls.keys]\n{lines}");
    toml::from_str::<Settings>(&file)
        .expect("the file loads")
        .controls
        .keys
}

/// The defaults are I for the pack/hold, H for talk, and Q for the drop.
#[test]
fn the_pack_is_on_i_and_the_drop_on_q() {
    let keys = Keymap::default();
    assert_eq!(
        (keys.pack, keys.talk, keys.drop),
        (KeyCode::KeyI, KeyCode::KeyH, KeyCode::KeyQ)
    );
}

/// A v0.20 settings file whose default pack sits on E (same as turning right) moves the pack to
/// I and moves push-to-talk off I to H.
#[test]
fn overlapping_e_pack_moves_to_i() {
    let keys = read("pack = \"KeyE\"\ndrop = \"KeyQ\"\ntalk = \"KeyI\"\n");
    assert_eq!(
        (keys.pack, keys.talk, keys.drop),
        (KeyCode::KeyI, KeyCode::KeyH, KeyCode::KeyQ)
    );
}

/// Custom pack and talk bindings chosen by the player are preserved, and an older file with pack
/// on I keeps it on I.
#[test]
fn a_chosen_pack_key_stays() {
    assert_eq!(read("pack = \"KeyB\"\n").pack, KeyCode::KeyB);
    let custom = read("pack = \"KeyB\"\ntalk = \"KeyI\"\n");
    assert_eq!((custom.pack, custom.talk), (KeyCode::KeyB, KeyCode::KeyI));
    let taken = read("pack = \"KeyI\"\nguide = \"KeyE\"\n");
    assert_eq!((taken.pack, taken.guide), (KeyCode::KeyI, KeyCode::KeyE));
}

/// An old file that strafes left on Q, as on an AZERTY keyboard, gets the drop on X and keeps I.
#[test]
fn a_strafe_on_q_puts_the_drop_on_x() {
    let keys = read("forward = \"KeyZ\"\nleft = \"KeyQ\"\npack = \"KeyI\"\n");
    assert_eq!(keys.left, KeyCode::KeyQ);
    assert_eq!((keys.pack, keys.drop), (KeyCode::KeyI, KeyCode::KeyX));
}

/// A file written with non-overlapping bindings keeps them, and the defaults survive a save.
#[test]
fn a_new_file_keeps_its_keys() {
    let keys = read("pack = \"KeyI\"\ndrop = \"KeyQ\"\nleft = \"KeyQ\"\n");
    assert_eq!(keys.pack, KeyCode::KeyI);
    assert_eq!((keys.left, keys.drop), (KeyCode::KeyQ, KeyCode::KeyQ));
    let saved = toml::to_string(&Settings::default()).expect("saved");
    let back: Settings = toml::from_str(&saved).expect("read back");
    assert_eq!(back.controls.keys, Keymap::default());
}

/// The dig mode is on F and the chat on T. A file that saved the dig mode on T moves it to F, and
/// keeps it on T when another action on the ground holds F, moving the chat to Enter so both work.
#[test]
fn a_dig_mode_on_t_moves_to_f() {
    let keys = Keymap::default();
    assert_eq!((keys.dig_mode, keys.chat), (KeyCode::KeyF, KeyCode::KeyT));
    let moved = read("dig_mode = \"KeyT\"\ndrop = \"KeyQ\"\n");
    assert_eq!((moved.dig_mode, moved.chat), (KeyCode::KeyF, KeyCode::KeyT));
    let kept = read("dig_mode = \"KeyT\"\nguide = \"KeyF\"\ndrop = \"KeyQ\"\n");
    assert_eq!((kept.dig_mode, kept.guide), (KeyCode::KeyT, KeyCode::KeyF));
    assert_eq!(kept.chat, KeyCode::Enter);
    assert_eq!(
        read("dig_mode = \"KeyY\"\ndrop = \"KeyQ\"\n").dig_mode,
        KeyCode::KeyY
    );
}
