//! What the player presses for a hint of the prompt line: a key, named as the layout prints it,
//! or a mouse button.

use bevy::prelude::*;

use crate::player::{PRIMARY, SECONDARY};
use crate::settings::KeyLabels;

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
}
