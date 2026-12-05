//! Stations: where the robot may craft. The workshop of the home base and a placed workbench, aimed
//! at, open every recipe. Away from both, the hands make only the recipes of
//! [`super::catalog::HAND`].

use super::catalog::Blueprint;

/// What the screen says when a recipe is asked for with no station in reach.
pub const NEEDED: &str =
    "Needs a workshop or a workbench. By hand: wood recipes, torch, workbench, stone pickaxes.";

/// What the screen says when an edge is to be dressed with no station in reach.
pub const DRESS_NEEDED: &str = "Dress an edge at a workshop or a workbench.";

/// What the screen says under the recipe tabs while no station is in reach.
pub const AWAY: &str = "No workshop or workbench in reach: hand recipes only.";

/// A place where every recipe can be made.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Station {
    /// The workbench in the workshop bay of the habitat of the home base.
    Workshop,
    /// A workbench the player crafted and placed.
    Workbench,
}

impl Station {
    /// Returns the name of the station, in lower case.
    pub fn name(self) -> &'static str {
        match self {
            Station::Workshop => "workshop",
            Station::Workbench => "workbench",
        }
    }
}

/// Returns why the recipe `blueprint` cannot be made at `station`, or nothing when it can.
pub fn refused(blueprint: &Blueprint, station: Option<Station>) -> Option<&'static str> {
    (station.is_none() && !blueprint.by_hand()).then_some(NEEDED)
}
