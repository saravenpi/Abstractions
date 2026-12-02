//! How the settings ask the hurt layer to show, and how near the robot is to ruin.

use crate::condition::{Condition, Part};
use crate::settings::{Flashes, HitIndicators, Settings};

/// How the settings ask the layer to show.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Manner {
    /// Share of their whole opacity everything shows at, 0 when the indicators are off.
    pub strength: f32,
    /// Whether a full-screen pulse may show: the red edge of a heavy blow.
    pub flash: bool,
    /// Whether the low-health edge breathes, or holds still.
    pub pulse: bool,
}

impl Manner {
    /// Reads the manner from `settings`, the defaults in a rig that has none: the hit indicators
    /// set the strength, reduced flashes take the pulse of a heavy blow and the breathing of the
    /// low-health edge away, and "Reduce motion" stills the breathing too.
    pub fn of(settings: Option<&Settings>) -> Manner {
        let play = settings.map(|settings| &settings.gameplay);
        let shown = play.map_or(HitIndicators::Full, |play| play.hit_indicators);
        let flash = play.is_none_or(|play| play.flashes == Flashes::Full);
        let still = play.is_some_and(|play| play.reduce_motion);
        Manner {
            strength: shown.strength(),
            flash,
            pulse: flash && !still,
        }
    }
}

/// Returns how near the robot is to ruin, from 1 (whole) to 0: the lowest of its integrity and
/// of the health of its head and its torso, the two parts it cannot lose.
pub fn peril(condition: &Condition) -> f32 {
    let vital = condition.of(Part::Head).min(condition.of(Part::Torso));
    condition.integrity().min(vital)
}
