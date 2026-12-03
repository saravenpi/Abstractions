//! Taking: the use button takes the thing on the ground the robot aims at into the pack, once it is
//! ready to take, as much as the pack has room for, by its slots and by the mass the robot carries,
//! alone and in a session alike. The prompt names the thing and its mass; a refusal says why in the banner.

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;

use super::codec::thing;
use super::show::Lies;
use super::tune::CRUMB;
use super::{Ground, Note, Shed, Thing};
use crate::craft::{Burden, Pack};
use crate::player::{Aimed, Interact, Verb};
use crate::settings::{Persistent, Settings};
use crate::space::Clock;

/// What a take reads: the keys and their bindings, the action the interact key does, the thing
/// aimed at, the things drawn on the ground, the mass the robot still carries and the universe time.
#[derive(SystemParam)]
pub struct Hands<'w, 's> {
    keys: Res<'w, ButtonInput<KeyCode>>,
    settings: Res<'w, Persistent<Settings>>,
    interact: ResMut<'w, Interact>,
    aim: Res<'w, Aimed>,
    lying: Query<'w, 's, &'static Lies>,
    burden: Res<'w, Burden>,
    clock: Option<Res<'w, Clock>>,
}

impl Hands<'_, '_> {
    /// Returns the thing on the ground the robot aims at, when it is ready to take.
    fn aimed(&self, ground: &Ground) -> Option<Lies> {
        let lies = self.lying.get(self.aim.entity?).ok().copied()?;
        let now = self.clock.as_ref().map_or(f64::MAX, |clock| clock.seconds);
        let ready = ground
            .pile
            .get(lies.id)
            .is_none_or(|lying| lying.ready(now));
        ready.then_some(lies)
    }
}

/// Returns the mass room in kilograms allowed by `pack`'s 24+6 slots for ground entry `id`.
pub(super) fn slot_room(ground: &Ground, pack: &Pack, id: u64) -> f32 {
    let Some(lying) = ground.pile.get(id) else {
        return f32::MAX;
    };
    match thing(lying) {
        Some(Thing::Heap(stack)) => pack.room_for(&stack.stuff) as f32 * stack.stuff.unit_mass(),
        Some(Thing::Tool(_) | Thing::Gun(_)) => {
            if pack.grid.iter().any(Option::is_none) {
                f32::MAX
            } else {
                0.0
            }
        }
        None => f32::MAX,
    }
}

/// Offers to take the thing the robot looks at, and takes it when the interact key goes down while
/// the prompt names the take, within the slots of the pack and the mass the robot still carries.
/// A pack without a slot, or too heavy for it, says so in the banner.
pub(super) fn take(
    mut hands: Hands,
    (mut ground, mut pack, mut shed): (ResMut<Ground>, ResMut<Pack>, ResMut<Shed>),
    mut notes: MessageWriter<Note>,
) {
    let Some(lies) = hands.aimed(&ground) else {
        return;
    };
    let grams = (lies.mass * 1e3).round() as u32;
    hands.interact.weighed(Verb::Take, lies.name, Some(grams));
    let key = hands.settings.controls.keys.ship.board;
    let named = hands
        .interact
        .chosen()
        .is_some_and(|o| o.thing == lies.name);
    if !named || !hands.interact.pressed(Verb::Take, &hands.keys, key) {
        return;
    }
    let slots = slot_room(&ground, &pack, lies.id);
    if slots < CRUMB {
        let line = format!(
            "Pack full: no slot for the {}. Free a slot first",
            lies.name
        );
        notes.write(Note(line));
        return;
    }
    let room = slots.min(hands.burden.room());
    let into = (&mut *pack, &mut *shed);
    if let Err(line) = ground.reach(lies.id, room, into) {
        notes.write(Note(line));
    }
}
