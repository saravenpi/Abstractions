//! Tests of old settings files under the controls that follow Minecraft: a file written before the
//! drop key moves the pack from its old default I to E and keeps a pack key the player chose; the
//! drop key takes Q, or X when the file binds Q on the ground; the old throw key is ignored. A file
//! that has the drop key keeps every key as it is. A dig mode saved on T, where the chat now opens,
//! moves to F.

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

/// The defaults are E for the pack and Q for the drop.
#[test]
fn the_pack_is_on_e_and_the_drop_on_q() {
    let keys = Keymap::default();
    assert_eq!((keys.pack, keys.drop), (KeyCode::KeyE, KeyCode::KeyQ));
}

/// An old file with the old default pack key and the old throw key moves the pack to E, takes Q
/// for the drop, and loads.
#[test]
fn an_old_default_pack_moves_to_e() {
    let keys = read("pack = \"KeyI\"\nthrow = \"KeyT\"\n");
    assert_eq!((keys.pack, keys.drop), (KeyCode::KeyE, KeyCode::KeyQ));
}

/// An old file with a pack key the player chose keeps it, and so does one whose E is taken on the
/// ground.
#[test]
fn a_chosen_pack_key_stays() {
    assert_eq!(read("pack = \"KeyB\"\n").pack, KeyCode::KeyB);
    let taken = read("pack = \"KeyI\"\nguide = \"KeyE\"\n");
    assert_eq!((taken.pack, taken.guide), (KeyCode::KeyI, KeyCode::KeyE));
}

/// An old file that strafes left on Q, as on an AZERTY keyboard, gets the drop on X.
#[test]
fn a_strafe_on_q_puts_the_drop_on_x() {
    let keys = read("forward = \"KeyZ\"\nleft = \"KeyQ\"\npack = \"KeyI\"\n");
    assert_eq!(keys.left, KeyCode::KeyQ);
    assert_eq!((keys.pack, keys.drop), (KeyCode::KeyE, KeyCode::KeyX));
}

/// A file written with the drop key keeps every key, the pack on I included, and the defaults
/// survive a save.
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
