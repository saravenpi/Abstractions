//! The lines of the chat: the last [`LINES`] said, each with the moment it was said, so a closed
//! chat shows a new line for a few seconds and then lets it fade.

use std::collections::VecDeque;

use bevy::prelude::*;

use super::tune::{FADE, LINES, SHOW};

/// Seconds a line is still drawn after it faded out, so the last frame of its fade is drawn at
/// no opacity at all.
const LAST_DRAW: f64 = 0.25;

/// One line of the chat and when it was said.
#[derive(Debug, Clone, PartialEq)]
pub struct Said {
    /// What the line says.
    pub words: String,
    /// Seconds of play when it was said.
    pub at: f64,
}

/// The last lines of the chat, oldest first, and whether the note about other players was told.
#[derive(Resource, Debug, Default)]
pub struct Log {
    /// The lines, oldest first, [`LINES`] at most.
    pub lines: VecDeque<Said>,
    /// Whether the chat already said that talking to other players comes later.
    pub noted: bool,
}

impl Log {
    /// Adds `words` said at `at` seconds, and forgets the oldest line past [`LINES`].
    pub fn say(&mut self, words: impl Into<String>, at: f64) {
        self.lines.push_back(Said {
            words: words.into(),
            at,
        });
        while self.lines.len() > LINES {
            self.lines.pop_front();
        }
    }

    /// Returns true while the newest line still shows or fades at `now` seconds.
    pub fn lit(&self, now: f64) -> bool {
        self.lines
            .back()
            .is_some_and(|line| now - line.at < SHOW + FADE + LAST_DRAW)
    }
}

/// Returns how opaque a line said at `at` seconds is at `now`: whole while the chat is `open` and
/// for [`SHOW`] seconds after it was said, then fading to nothing over [`FADE`] seconds.
pub fn alpha(at: f64, now: f64, open: bool) -> f32 {
    if open {
        return 1.0;
    }
    let past = now - at - SHOW;
    (1.0 - past / FADE).clamp(0.0, 1.0) as f32
}
