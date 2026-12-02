//! The rule that opens crafting: a recipe is made at the workshop of the home base or at a placed
//! workbench, and away from both only the hand recipes and the hand-knapped tools are. The pack
//! tab opens anywhere.

use super::catalog_ui::filtered_recipes;
use super::click::Press;
use super::deeds::Deed;
use crate::craft::build::station::{refused, refused_tool};

impl Deed<'_> {
    /// Returns why `press` cannot be done where the robot stands, or nothing when it can: making
    /// the focused recipe or the focused tool with no station in reach, unless it is made by hand.
    pub(super) fn barred(&self, press: Press) -> Option<&'static str> {
        let station = self.here.station();
        match press {
            Press::CraftBatch(_) => {
                let bench = &self.bench;
                let recipes = filtered_recipes(bench.category, &self.pack, bench.bullet_mineral);
                let focused = recipes.get(bench.recipe_idx.min(recipes.len().saturating_sub(1)));
                focused.and_then(|blueprint| refused(blueprint, station))
            }
            Press::Make => {
                let stock = self.pack.stock();
                let head = self
                    .chosen()
                    .map(|tool| stock[usize::from(tool.design.of[1])].stuff);
                head.and_then(|head| refused_tool(&head, station))
            }
            _ => None,
        }
    }
}
