//! Stations: where the robot may craft. The workshop of the home base and a placed workbench open
//! every recipe within reach. Away from both, the hands make only the recipes of
//! [`super::catalog::HAND`] and the tools whose head needs no forge: stone, bone and wood.

use bevy::math::DVec3;

use super::catalog::Blueprint;
use crate::craft::matter::{Mineral, Stuff};

/// Farthest the robot stands from a placed workbench and still crafts at it, in metres.
pub const BENCH_REACH: f64 = 5.0;

/// Farthest the robot stands from the bench of the home workshop, along the ground, and still
/// crafts at it, in metres: the canopy is 4.4 m by 3.6 m, so this is a step outside its posts.
pub const WORKSHOP_REACH: f64 = 6.0;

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

/// Returns the station in reach of the robot at `me`: the home workshop when `at_home` says the
/// robot stands by it, else a workbench when one of the placed `benches` is within
/// [`BENCH_REACH`]. Every position is in the same frame, in metres.
pub fn in_reach(
    me: DVec3,
    at_home: bool,
    benches: impl IntoIterator<Item = DVec3>,
) -> Option<Station> {
    if at_home {
        return Some(Station::Workshop);
    }
    benches
        .into_iter()
        .any(|bench| bench.distance(me) <= BENCH_REACH)
        .then_some(Station::Workbench)
}
