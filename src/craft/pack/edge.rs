//! The edge of a made tool: how far into its life it is, when it is dull, and dressing it again.
//!
//! Every blow that lands counts on the edge. Once it has taken the blows of its life the edge is
//! dull and glances off everything. Dressing it, knapping a stone edge or honing a metal one, takes
//! one unit of the mineral of its head and starts its life again.

use super::words::called;
use super::{Item, Pack};
use crate::craft::build::{Joint, Place, edged, lives, swing};

impl Item {
    /// Returns how far into its life the edge of the item is at `place`, 0 fresh to 1 dull, or
    /// nothing when its head is blunt: it has no edge to lose, so it has no condition to show.
    pub fn worn(&self, place: &Place) -> Option<f32> {
        let build = self.build().filter(edged)?;
        let lives = lives(&build, &swing(&build, place));
        Some(self.recipe.wear.edge(&lives))
    }

    /// Returns true when the edge of the item is worn out at `place`: it glances off everything
    /// until it is dressed.
    pub fn dull(&self, place: &Place) -> bool {
        self.worn(place).is_some_and(|worn| worn >= 1.0)
    }
}

impl Pack {
    /// Dresses the edge of the tool `id` used at `place`: takes one unit of the mineral of its head
    /// and starts the life of its edge again. Returns what was done, or why nothing was, in words.
    pub fn dress(&mut self, id: u32, place: &Place) -> Result<String, String> {
        let item = self.item(id).ok_or("Choose a tool to dress its edge.")?;
        let name = item.name();
        let worn = item
            .worn(place)
            .ok_or_else(|| format!("The {name} is blunt: it has no edge to dress."))?;
        if worn <= 0.0 {
            return Err(format!("The edge of the {name} is fresh."));
        }
        let head = *item.part(1).ok_or("This tool has no head.")?;
        if !self.take_count(&head, 1) {
            return Err(format!("Dressing the {name} takes 1 {}.", called(&head)));
        }
        if let Some(item) = self.items.iter_mut().find(|item| item.id == id) {
            item.recipe.wear.repair(Joint::Edge);
        }
        Ok(format!("Dressed the edge of the {name}."))
    }

    /// Starts the edge life of every tool again when the pack was saved by a release before 0.18,
    /// `version`: those counted blows that dulled nothing, so a tool would load dull.
    pub fn sharpen_older(&mut self, version: &str) {
        let mut parts = version
            .split('.')
            .map(|part| part.parse::<u32>().unwrap_or(0));
        if (parts.next().unwrap_or(0), parts.next().unwrap_or(0)) >= (0, 18) {
            return;
        }
        for item in &mut self.items {
            item.recipe.wear.repair(Joint::Edge);
        }
    }
}
