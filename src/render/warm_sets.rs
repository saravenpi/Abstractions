//! The sets of passes the game camera can carry, and which one it draws with in each phase of the
//! warm-up.

use super::Warmed;

/// Every set of passes the game camera can carry, ambient occlusion then its depth and normal
/// prepasses: both on the ground, the prepasses alone near water or in an entry sheath, none high
/// up. Occlusion never goes without its prepasses.
pub const SETS: [(bool, bool); 3] = [(true, true), (false, true), (false, false)];

impl Warmed {
    /// Returns the passes the camera draws with in this frame, when it would carry `here` where it
    /// stands and the setting `allowed` lets it carry ambient occlusion: its own in the first phase,
    /// then each of the other [`SETS`] it can carry in turn.
    pub fn passes(&self, allowed: bool, here: (bool, bool)) -> (bool, bool) {
        let others = || {
            SETS.into_iter()
                .filter(|set| *set != here && (allowed || !set.0))
        };
        let count = others().count();
        match self.other && count > 0 {
            true => others()
                .nth(self.phase.saturating_sub(1) as usize % count)
                .unwrap_or(here),
            false => here,
        }
    }
}
