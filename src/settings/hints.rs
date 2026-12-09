//! When the notice of the current quest step shows over the game: always, briefly when a step
//! appears and while the hint key is held, or never. A file written before the steps had the
//! bool `quest_tracker` still loads: on reads as Briefly and off as Never.

use serde::{Deserialize, Serialize};

/// When the current quest step shows over the game.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum GuideHints {
    /// The step stays over the game for as long as the player controls the game.
    Always,
    /// The step shows for a few seconds when it appears, and again while the board computer key
    /// is held.
    #[default]
    Briefly,
    /// The step does not show over the game. The journey screen still shows it.
    Never,
}

impl GuideHints {
    /// Every step, from the most shown to the least.
    pub const ALL: [GuideHints; 3] = [Self::Always, Self::Briefly, Self::Never];

    /// Returns the name of the step, as the settings show it.
    pub const fn label(self) -> &'static str {
        match self {
            Self::Always => "Always",
            Self::Briefly => "Briefly",
            Self::Never => "Never",
        }
    }

    /// Returns the step `dir` places from this one, staying on the first and the last.
    pub fn moved(self, dir: i32) -> Self {
        let at = Self::ALL.iter().position(|step| *step == self).unwrap_or(1) as i32;
        Self::ALL[(at + dir).clamp(0, 2) as usize]
    }
}

/// A guide hints value as a file holds it: the name of a step, or the switch of an older file.
#[derive(Deserialize)]
#[serde(untagged)]
enum Read {
    /// A step by its name.
    Step(GuideHints),
    /// The quest tracker switch of a file written before the steps.
    Switch(bool),
}

/// Reads the guide hints from a step name, or from the quest tracker switch of an older file.
pub(super) fn read<'de, D: serde::Deserializer<'de>>(reader: D) -> Result<GuideHints, D::Error> {
    Ok(match Read::deserialize(reader)? {
        Read::Step(step) => step,
        Read::Switch(true) => GuideHints::Briefly,
        Read::Switch(false) => GuideHints::Never,
    })
}
