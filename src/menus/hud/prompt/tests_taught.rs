//! Tests of the mouse caps of the prompt: keys always show, the mouse buttons never, but the hold of
//! the left button until it has been learnt.

use super::cue::{Cue, TAUGHT};
use super::taught::learnt;
use crate::player::{PRIMARY, SECONDARY};
use crate::settings::KeyLabels;

/// A right click shows no cap, a left click held shows "Hold left mouse" until the player has landed
/// [`TAUGHT`] blows that way, and then nothing; a key always shows.
#[test]
fn the_prompt_names_keys_and_only_the_unlearnt_hold() {
    let labels = KeyLabels::default();
    assert_eq!(Cue::Mouse(SECONDARY).cap(&labels, 0), "");
    assert_eq!(Cue::Mouse(PRIMARY).cap(&labels, 0), "Hold left mouse");
    assert_eq!(
        Cue::Mouse(PRIMARY).cap(&labels, TAUGHT - 1),
        "Hold left mouse"
    );
    assert_eq!(Cue::Mouse(PRIMARY).cap(&labels, TAUGHT), "");
    let key = Cue::Key(bevy::prelude::KeyCode::KeyR);
    assert_eq!(key.cap(&labels, TAUGHT), key.label(&labels));
    assert!(!key.cap(&labels, 0).is_empty());
}

/// The count grows by the blows landed and stops at [`TAUGHT`], so it is saved a few times at most.
#[test]
fn the_count_of_held_blows_stops_once_learnt() {
    assert_eq!(learnt(0, 0), 0);
    assert_eq!(learnt(0, 2), 2);
    assert_eq!(learnt(2, 5), TAUGHT);
    assert_eq!(learnt(TAUGHT, 1), TAUGHT);
    assert_eq!(learnt(1, usize::MAX), TAUGHT);
}
