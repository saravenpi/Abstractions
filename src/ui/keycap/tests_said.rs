//! Tests of text that names keys: a sentence splits into words and one keycap per key, a full
//! stop stands against its key, a line of keys gives one keycap per key with the words that join
//! them, and the inline helper lays a sentence out as small words and keycaps.

use bevy::ecs::system::RunSystemOnce;
use bevy::prelude::*;

use super::{KeyName, Piece, Said, mark, pieces, spell};
use crate::ui::{KeyLine, KeySlot, key_words, theme};

/// Returns a word of a sentence that stands apart from the piece before it.
fn word(said: &str) -> Piece {
    Piece::Word(said.to_string(), false)
}

/// Returns a keycap.
fn cap(name: &str) -> Piece {
    Piece::Cap(name.to_string())
}

/// A sentence gives its words and one keycap per marked key; a full stop after a key stands
/// against it, and a name with a space stays one keycap.
#[test]
fn a_sentence_splits_into_words_and_keycaps() {
    let said = format!("Take off first: hold {}.", mark("Space"));
    let read = pieces(&said, Said::Words(theme::TEXT));
    let mut wanted: Vec<Piece> = ["Take", "off", "first:", "hold"].map(word).to_vec();
    wanted.extend([cap("Space"), Piece::Word(".".to_string(), true)]);
    assert_eq!(read, wanted);
    let right = format!("Press {} or {} the ground", mark("B"), mark("Right click"));
    let read = pieces(&right, Said::Words(theme::TEXT));
    assert_eq!(read[1], cap("B"));
    assert_eq!(read[3], cap("Right click"));
    assert_eq!(
        read.iter()
            .filter(|piece| matches!(piece, Piece::Cap(_)))
            .count(),
        2
    );
}

/// A line of keys gives one keycap per key and keeps the words that join them as words: two
/// arrows are two keycaps, a mouse button in two words is one, hold and plus are words, and
/// keys marked with nothing between them share one keycap.
#[test]
fn a_line_of_keys_gives_one_keycap_per_key() {
    let glue = |said: &str| Piece::Glue(said.to_string());
    assert_eq!(
        pieces("K or Esc", Said::Keys),
        [cap("K"), glue("or"), cap("Esc")]
    );
    assert_eq!(pieces("Up Down", Said::Keys), [cap("Up"), cap("Down")]);
    assert_eq!(pieces("Left mouse", Said::Keys), [cap("Left mouse")]);
    let held = pieces("Hold Shift + Click", Said::Keys);
    assert_eq!(held, [glue("Hold"), cap("Shift"), glue("+"), cap("Click")]);
    let marked = format!("Drag or {} {}", mark("W"), mark("A"));
    let read = pieces(&marked, Said::Keys);
    assert_eq!(read, [cap("Drag"), glue("or"), cap("W"), cap("A")]);
    assert!(pieces("", Said::Keys).is_empty());
    let touching = ["W", "A", "S", "D"].map(mark).concat();
    assert_eq!(pieces(&touching, Said::Keys), [cap("WASD")]);
}

/// The inline helper lays out "Dig 0.6 m down here: aim at the ground and press H" as its eleven
/// words in small text and one keycap that holds H, with no bracket anywhere.
#[test]
fn the_inline_helper_puts_one_keycap_in_a_sentence() {
    let template = "Dig 0.6 m down here: aim at the ground and press {}";
    let line = KeyLine::new(template, [KeySlot::Fixed(KeyCode::KeyH)]);
    let mut world = World::new();
    let row = world.spawn(key_words(line, theme::TEXT)).id();
    world
        .run_system_once(spell)
        .expect("the sentence is laid out");
    let kids = world.get::<Children>(row).expect("pieces").to_vec();
    let said = |kid: &Entity| world.get::<Text>(*kid).unwrap().0.clone();
    let caps: Vec<String> = kids
        .iter()
        .filter(|kid| world.get::<KeyName>(**kid).is_some())
        .map(said)
        .collect();
    assert_eq!(caps, ["H"]);
    assert_eq!(kids.len(), 12);
    assert_eq!(said(&kids[11]), "H");
    assert!(kids.iter().all(|kid| !said(kid).contains(['[', ']'])));
    let words = &kids[..11];
    let colour = |kid: &Entity| world.get::<TextColor>(*kid).unwrap().0;
    assert!(words.iter().all(|kid| colour(kid) == theme::TEXT));
    assert_eq!(world.get::<Node>(row).unwrap().flex_wrap, FlexWrap::Wrap);
}
