//! When the climate line speaks. It has news for [`HOLD`] seconds when the word of the weather
//! changes, when a reading comes back after none (arrival in the air of a planet, the start of a
//! session) and when the ship touches down. It keeps speaking for as long as the weather is a
//! warning. The rest of the time it is quiet and the corner is empty.

#[cfg(test)]
mod tests;

use bevy::prelude::*;

use crate::menus::hud::context::Context;

/// Seconds the line stays after news.
pub const HOLD: f32 = 6.0;

/// Returns whether the weather `word` is a warning, which the line never fades on: a storm and
/// blowing dust, the two that hide the ground and the way.
pub fn warns(word: &str) -> bool {
    matches!(word, "storm" | "dust")
}

/// What the climate line last told, kept on the line.
#[derive(Component, Debug, Clone, Copy, PartialEq, Default)]
pub struct Told {
    /// The word of the weather it last wrote, or nothing while it had no reading.
    word: Option<&'static str>,
    /// Whether the ship was flying in the air when it last looked.
    flying: bool,
    /// The time in seconds until which its last news shows.
    until: f32,
}

impl Told {
    /// Hears `word`, the weather where the player is or nothing without a reading, in `context`
    /// at `at` seconds, and returns whether the line speaks.
    pub fn hear(&mut self, word: Option<&'static str>, context: Context, at: f32) -> bool {
        let touchdown = self.flying && context == Context::ShipLanded;
        self.flying = context == Context::ShipAir;
        let Some(word) = word else {
            self.word = None;
            self.until = at;
            return false;
        };
        if self.word != Some(word) || touchdown {
            self.until = at + HOLD;
        }
        self.word = Some(word);
        at < self.until || warns(word)
    }
}
