//! Stations: where the robot may craft. The workshop of the home base and a placed workbench, aimed
//! at, open every recipe. Away from both, the hands make only the recipes of
//! [`super::catalog::HAND`] and the tools whose head needs no forge: stone, bone and wood.

use super::catalog::Blueprint;
use crate::craft::matter::{Mineral, Stuff};

/// What the screen says when a recipe is asked for with no station in reach.
pub const NEEDED: &str = "Needs a workshop or a workbench. By hand: wood recipes, torch, workbench, stone and bone tools.";

/// What the screen says under the recipe tabs while no station is in reach.
pub const AWAY: &str = "No workshop or workbench in reach: hand recipes only.";

/// The stones a hand knaps into a tool head with another stone, with no bench.
pub const HAND_STONES: [Mineral; 5] = [
    Mineral::Basalt,
    Mineral::Obsidian,
    Mineral::Flint,
    Mineral::Ice,
    Mineral::Quartz,
];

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

/// Returns true when a tool whose head is made of `head` is made by hand: a knappable stone, or
/// anything that is not a mineral. Ore, metal and crystal heads need a station.
pub fn knapped(head: &Stuff) -> bool {
    match head {
        Stuff::Mineral(stone) => HAND_STONES.contains(stone),
        _ => true,
    }
}

/// Returns why the recipe `blueprint` cannot be made at `station`, or nothing when it can.
pub fn refused(blueprint: &Blueprint, station: Option<Station>) -> Option<&'static str> {
    (station.is_none() && !blueprint.by_hand()).then_some(NEEDED)
}

/// Returns why a tool with a head of `head` cannot be made at `station`, or nothing when it can.
pub fn refused_tool(head: &Stuff, station: Option<Station>) -> Option<&'static str> {
    (station.is_none() && !knapped(head)).then_some(NEEDED)
}
