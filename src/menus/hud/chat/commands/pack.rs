//! The commands that fill the pack: the starter tools, the whole arsenal, and stones.

use bevy::prelude::*;

use crate::avatar::strike::starter;
use crate::craft::Pack;
use crate::craft::matter::{Mineral, Stuff};
use crate::craft::pack::mineral_name;

/// How many stones `/give` puts in the pack when no number is given.
const UNITS: u16 = 10;

/// Returns the pack of `world`, or why there is none.
fn pack(world: &mut World) -> Result<Mut<'_, Pack>, String> {
    world
        .get_resource_mut::<Pack>()
        .ok_or_else(|| "No pack in this world.".to_string())
}

/// Holds the next starter tool: a basalt javelin, then a club, then empty hands.
pub fn tools(world: &mut World, _args: &[&str]) -> Result<String, String> {
    starter::next_tool(world)
}

/// Empties the pack and fills it with the whole arsenal.
pub fn arsenal(world: &mut World, _args: &[&str]) -> Result<String, String> {
    starter::arsenal(&mut *pack(world)?);
    Ok("The pack holds the whole arsenal.".to_string())
}

/// Returns the mineral called `name`, whatever its case, or why there is none.
fn mineral(name: &str) -> Result<Mineral, String> {
    let name = name.to_lowercase();
    Mineral::ALL
        .into_iter()
        .find(|mineral| mineral_name(*mineral) == name)
        .ok_or_else(|| format!("No mineral called {name}."))
}

/// Puts stones of the mineral named first in `args` in the pack: as many as the second word
/// says, or [`UNITS`].
pub fn give(world: &mut World, args: &[&str]) -> Result<String, String> {
    let named = args
        .first()
        .ok_or_else(|| "Name a mineral, such as copper.".to_string())?;
    let mineral = mineral(named)?;
    let wanted = match args.get(1) {
        Some(units) => units
            .parse::<u16>()
            .map_err(|_| format!("{units} is not a number of units."))?,
        None => UNITS,
    };
    let kept = pack(world)?.add_stack(Stuff::Mineral(mineral), mineral.material(), wanted);
    let name = mineral_name(mineral);
    match kept == wanted {
        true => Ok(format!("Gave {kept} {name}.")),
        false => Ok(format!(
            "The pack took {kept} of {wanted} {name}: it is full."
        )),
    }
}
