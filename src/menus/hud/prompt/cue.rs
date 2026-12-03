//! What the player presses for a hint of the prompt line: a key, named as the layout prints it,
//! or a mouse button. The cap shows keys only: every player knows the mouse buttons, and the action
//! word says that a click does something here. The one cue no click tells, holding the left button
//! to break, is named until the player has landed [`TAUGHT`] blows that way.

use bevy::prelude::*;

use crate::player::{PRIMARY, SECONDARY};
use crate::settings::KeyLabels;

/// Blows landed by holding the left mouse button after which the prompt stops naming the hold.
pub const TAUGHT: u8 = 3;

/// What the player presses for a hint: a key, or a mouse button.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cue {
    /// A key of the keyboard.
    Key(KeyCode),
    /// A button of the mouse.
    Mouse(MouseButton),
}

impl From<KeyCode> for Cue {
    fn from(key: KeyCode) -> Self {
        Cue::Key(key)
    }
}

impl Cue {
    /// Returns the name the cap shows: a key as `labels` print it, or the mouse button in words.
    pub fn label(self, labels: &KeyLabels) -> String {
        match self {
            Cue::Key(key) => labels.label(key),
            Cue::Mouse(PRIMARY) => "Left mouse".to_string(),
            Cue::Mouse(SECONDARY) => "Right mouse".to_string(),
            Cue::Mouse(_) => "Mouse".to_string(),
        }
    }

    /// Returns what the cap of the prompt shows for this cue, after `held` blows landed by holding
    /// the left mouse button: a key as `labels` print it, the hold of the left button while it is
    /// still being learnt, and nothing for any other mouse button.
    pub fn cap(self, labels: &KeyLabels, held: u8) -> String {
        match self {
            Cue::Key(_) => self.label(labels),
            Cue::Mouse(PRIMARY) if held < TAUGHT => "Hold left mouse".to_string(),
            Cue::Mouse(_) => String::new(),
        }
    }
}
