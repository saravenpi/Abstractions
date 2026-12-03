//! The rule that opens crafting: a recipe is made at the workshop of the home base or at a placed
//! workbench, and away from both only the hand recipes and the hand-knapped tools are. The Craft
//! tab lists only what can be made where the robot stands; this rule still refuses anything else
//! in words. The guide makes nothing, and the pack tab opens anywhere.

use super::bench::Pane;
use super::catalog_panel::chosen;
use super::click::Press;
use super::deeds::Deed;
use super::guide::MAKES_NOTHING;
use crate::craft::build::station::{refused, refused_tool};

impl Deed<'_> {
    /// Returns why `press` cannot be done where the robot stands, or nothing when it can: making
    /// anything on the guide, or the focused recipe or the focused tool with no station in reach,
    /// unless it is made by hand.
    pub(super) fn barred(&self, press: Press) -> Option<&'static str> {
        let station = self.here.station();
        let guide = (self.bench.pane == Pane::Recipes).then_some(MAKES_NOTHING);
        match press {
            Press::CraftBatch(_) => guide.or_else(|| {
                chosen(&self.pack, &self.bench, station).and_then(|bp| refused(bp, station))
            }),
            Press::Make => guide.or_else(|| {
                let stock = self.pack.stock();
                let head = self
                    .chosen()
                    .map(|tool| stock[usize::from(tool.design.of[1])].stuff);
                head.and_then(|head| refused_tool(&head, station))
            }),
            _ => None,
        }
    }
}
