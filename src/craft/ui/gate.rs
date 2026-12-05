//! The rule that opens crafting: a recipe is made at the workshop of the home base or at a placed
//! workbench, and away from both only the hand recipes are. The Craft
//! tab lists only what can be made where the robot stands; this rule still refuses anything else
//! in words. The guide makes nothing, and the pack tab opens anywhere. An edge is dressed only at a
//! station: in the field a dull tool stays dull.

use super::bench::Pane;
use super::catalog_panel::chosen;
use super::click::Press;
use super::deeds::Deed;
use super::guide::MAKES_NOTHING;
use crate::craft::build::station::{DRESS_NEEDED, refused};

impl Deed<'_> {
    /// Returns why `press` cannot be done where the robot stands, or nothing when it can: making
    /// anything on the guide, or the focused recipe with no station in reach, unless it is made by
    /// hand, and dressing an edge with no station in reach.
    pub(super) fn barred(&self, press: Press) -> Option<&'static str> {
        let station = self.here.station();
        let guide = (self.bench.pane == Pane::Recipes).then_some(MAKES_NOTHING);
        match press {
            Press::CraftBatch(_) => guide.or_else(|| {
                chosen(&self.pack, &self.bench, station).and_then(|bp| refused(bp, station))
            }),
            Press::Dress => station.is_none().then_some(DRESS_NEEDED),
            _ => None,
        }
    }
}
