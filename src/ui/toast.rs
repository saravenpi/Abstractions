//! The toast: a short message the game shows the player when something happens. Any area writes
//! a [`Toast`]; the interface draws it, stacks it and lets it leave.

use bevy::prelude::*;

use super::icon::Icon;

/// How much a toast matters, which picks its tone, its sound and how long it stays.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Weight {
    /// Something ordinary happened: an item picked up, a game saved.
    #[default]
    Note,
    /// Something the player worked for: a craft done, a quest step met.
    Good,
    /// Something the player should act on: a full pack, a part breaking.
    Warn,
    /// Something rare: an achievement, a discovery, a quest finished.
    Great,
}

/// Asks the interface to show the player a short message.
#[derive(Message, Debug, Clone, PartialEq, Eq)]
pub struct Toast {
    /// The picture beside the words.
    pub icon: Icon,
    /// What happened, in a few words. A title that ends in a plus sign and a number, such as
    /// `Iron ore +3` or `Flint +0.4 kg`, counts up when the same thing is gained again.
    pub title: String,
    /// One more line that says what it means or what to do next.
    pub detail: Option<String>,
    /// How much it matters.
    pub weight: Weight,
}

impl Toast {
    /// Returns an ordinary toast with one line.
    pub fn note(icon: Icon, title: impl Into<String>) -> Self {
        Self {
            icon,
            title: title.into(),
            detail: None,
            weight: Weight::Note,
        }
    }

    /// Returns the same toast with a second line.
    pub fn with_detail(mut self, detail: impl Into<String>) -> Self {
        self.detail = Some(detail.into());
        self
    }

    /// Returns the same toast with another weight.
    pub fn weighing(mut self, weight: Weight) -> Self {
        self.weight = weight;
        self
    }
}
