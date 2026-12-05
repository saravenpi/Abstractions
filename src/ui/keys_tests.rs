//! Key hint tests: a hint is its label, then its keys in keycaps the set gap away, and a legend
//! keeps its hints apart by the wider gap. The back action and the no-key buttons show no key.

use bevy::ecs::system::RunSystemOnce;
use bevy::prelude::*;

use super::keycap::{KeyName, KeyWords, spell};
use super::keys::{HINT_GAP, HintLabel, KEY_GAP, Legend, hints, legend};
use super::theme;
use crate::ui::{Icon, Skin, Tone, action, action_no_key, back, key_button, pointer_button};

/// Returns the names in the keycaps under `row`, in order.
fn caps(world: &World, row: Entity) -> Vec<String> {
    let kids = world.get::<Children>(row).map(|kids| kids.to_vec());
    kids.unwrap_or_default()
        .into_iter()
        .filter(|kid| world.get::<KeyName>(*kid).is_some())
        .map(|kid| world.get::<Text>(kid).unwrap().0.clone())
        .collect()
}

/// Every entry of a legend is what the key does in the primary text colour, then a row of its
/// keys in keycaps, with the gap of a key between them, and the entries are the gap of a legend
/// apart. "K or Esc" is two keycaps and "Up Down" two, and no key is written in brackets.
#[test]
fn every_legend_entry_is_a_label_then_its_keycaps() {
    let pairs = [
        ("Go", "G"),
        ("Zoom or scroll", "Wheel"),
        ("Close", "K or Esc"),
        ("Choose", "Up Down"),
    ];
    let wanted: [&[&str]; 4] = [&["G"], &["Wheel"], &["K", "Esc"], &["Up", "Down"]];
    let mut world = World::new();
    let row = world.spawn(legend(hints(&pairs))).id();
    world.run_system_once(spell).expect("the keys are laid out");
    assert!(world.get::<Legend>(row).is_some());
    assert_eq!(world.get::<Node>(row).unwrap().column_gap, px(HINT_GAP));
    let entries = world.get::<Children>(row).unwrap().to_vec();
    assert_eq!(entries.len(), pairs.len());
    for ((entry, (words, _)), keys) in entries.into_iter().zip(pairs).zip(wanted) {
        assert_eq!(world.get::<Node>(entry).unwrap().column_gap, px(KEY_GAP));
        let parts = world.get::<Children>(entry).unwrap().to_vec();
        assert_eq!(parts.len(), 2);
        assert!(world.get::<HintLabel>(parts[0]).is_some());
        assert_eq!(world.get::<Text>(parts[0]).unwrap().0, words);
        assert_eq!(world.get::<TextColor>(parts[0]).unwrap().0, theme::TEXT);
        assert!(world.get::<KeyWords>(parts[1]).is_some());
        let shown = caps(&world, parts[1]);
        assert_eq!(shown, keys);
        assert!(shown.iter().all(|name| !name.contains(['[', ']'])));
    }
    const { assert!(KEY_GAP >= theme::S3 && HINT_GAP > KEY_GAP) };
}

/// Returns how many keycap rows a fresh world holds once `bundle` is spawned in it.
fn keycaps(bundle: impl Bundle) -> usize {
    let mut world = World::new();
    world.spawn(bundle);
    world.query::<&KeyWords>().iter(&world).count()
}

/// The back action and the no-key buttons show no key; an action given a key shows it once.
#[test]
fn back_and_the_no_key_buttons_show_no_key() {
    assert_eq!(keycaps(back("Back")), 0);
    assert_eq!(keycaps(action_no_key(Icon::Back, "Close", Tone::Plain)), 0);
    assert_eq!(keycaps(pointer_button(Icon::Back, "Close", Skin::Glass)), 0);
    assert_eq!(keycaps(action(Icon::Back, "Back", "Esc", Tone::Plain)), 1);
    assert_eq!(
        keycaps(key_button(Icon::Back, "Back", "Esc", Skin::Glass)),
        1
    );
}
