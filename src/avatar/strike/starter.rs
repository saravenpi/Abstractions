//! Starter tools, in dev builds only: the chat command `/tools` puts a javelin, then a club, then
//! nothing in the hotbar of the pack, each the weapon of the catalogue with a head of basalt, the
//! stone of every world, and held from there. The command `/arsenal` empties the pack and fills it
//! with the whole arsenal: every hand weapon, every gun and rounds for each.

use bevy::prelude::*;

use crate::craft::arms;
use crate::craft::arms::{FORMS, HEADS};
use crate::craft::build::Figure;
use crate::craft::gun::KINDS;
use crate::craft::matter::Mineral;
use crate::craft::pack::SLOTS;
use crate::craft::{Burden, Pack};

/// How many rounds of each kind the arsenal comes with.
const ROUNDS: u16 = 120;

/// Which starter tool comes next: 1 the javelin, 2 the club, 0 an empty hand.
#[derive(Resource, Debug, Default)]
struct Turn(u8);

/// Empties `pack` and fills it with every gun, rounds for each, then every hand weapon, each with
/// a head of another stone, as far as the pack has room.
pub fn arsenal(pack: &mut Pack) {
    *pack = Pack::default();
    for (at, kind) in KINDS.into_iter().enumerate() {
        let ammo = kind.stats().ammo;
        let stuff = ammo.stuff(ammo.minerals()[0]);
        pack.keep_gun(kind, HEADS[(at * 2 + 3) % HEADS.len()]);
        if let Some(material) = stuff.material(None) {
            pack.add_stack(stuff, material, ROUNDS);
        }
    }
    for (at, form) in FORMS.iter().enumerate() {
        if let Err(why) = arms::make(pack, form.figure, HEADS[at % HEADS.len()], 1) {
            info!("arsenal {:?}: {why}", form.figure);
        }
    }
}

/// Puts the next starter tool in the pack of `world` and holds it: a javelin, a club, then an
/// empty slot, round again. Returns what the hands hold now, or why nothing was made.
pub fn next_tool(world: &mut World) -> Result<String, String> {
    let turn = {
        let mut turn = world.get_resource_or_insert_with(Turn::default);
        turn.0 = (turn.0 + 1) % 3;
        turn.0
    };
    let capacity = world
        .get_resource::<Burden>()
        .map_or(0.0, |burden| burden.capacity);
    let mut pack = world
        .get_resource_mut::<Pack>()
        .ok_or_else(|| "No pack in this world.".to_string())?;
    hand(&mut pack, turn, capacity)
}

/// Makes the starter tool of `turn` in `pack` and selects its hotbar slot, or selects an empty
/// slot on the turn of the empty hand. `capacity` is what the robot can carry, in kilograms.
fn hand(pack: &mut Pack, turn: u8, capacity: f32) -> Result<String, String> {
    let figure = [None, Some(Figure::Javelin), Some(Figure::Club)][usize::from(turn)];
    let Some(figure) = figure else {
        let empty = pack.bar.slots.iter().position(Option::is_none);
        pack.bar.select(empty.unwrap_or(SLOTS));
        return Ok("Empty hands.".to_string());
    };
    arms::make(pack, figure, Mineral::Basalt, 1)
        .map_err(|why| format!("No {}: {why}", figure.word()))?;
    let id = pack.items.last().map(|item| item.id);
    let slot = pack.bar.slots.iter().position(|s| id.is_some() && *s == id);
    pack.bar.select(slot.unwrap_or(SLOTS));
    Ok(format!(
        "Holding a basalt {}, carrying {:.1} of {:.1} kg.",
        figure.word(),
        pack.mass(),
        capacity
    ))
}
