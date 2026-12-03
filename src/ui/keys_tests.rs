//! Key hint tests: a hint is its label, then its keys in keycaps the set gap away, and a legend
//! keeps its hints apart by the wider gap.

use bevy::ecs::system::RunSystemOnce;
use bevy::prelude::*;

use super::keycap::{KeyName, KeyWords, spell};
use super::keys::{HINT_GAP, HintLabel, KEY_GAP, Legend, hints, legend};
use super::theme;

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
