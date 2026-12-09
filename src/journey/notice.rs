//! When the notice of the current quest step shows over the game, by the guide hints setting.
//! Always keeps it up while the player controls the game. Briefly shows it for a few seconds
//! after a step appears, and again while the hint key is held; it never shows in the air, in a
//! fight or in a hurry. The caller reads the facts from the HUD and the keys, and gives them here.

use crate::settings::GuideHints;
use crate::ui::motion;

/// Seconds after the last blow, struck or taken, that the player still counts as in a fight.
pub const FIGHT: f32 = 6.0;

/// What the rule reads about the player at this moment.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Facts {
    /// The setting of the guide hints.
    pub hints: GuideHints,
    /// Whether the player walks or swims on the ground, or sits in the ship on it: not in the
    /// air and not in space.
    pub calm: bool,
    /// Seconds since the current step appeared.
    pub since: f32,
    /// Whether the hint key is held.
    pub held: bool,
    /// Whether a blow struck or landed within [`FIGHT`] seconds.
    pub fight: bool,
    /// Whether the player sprints.
    pub hurry: bool,
}

/// Returns whether the notice shows for `facts`.
pub fn shows(facts: Facts) -> bool {
    match facts.hints {
        GuideHints::Always => true,
        GuideHints::Never => false,
        GuideHints::Briefly => {
            facts.calm
                && !facts.fight
                && !facts.hurry
                && (facts.since < motion::GUIDE || facts.held)
        }
    }
}
