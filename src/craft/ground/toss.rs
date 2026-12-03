//! Dropping the held item with the drop key, as in Minecraft: the key alone lets go of one of the
//! held stack, or of the held tool or gun, and with Ctrl of the whole stack. What is let go goes
//! into [`Shed`], which puts it down ahead of the robot. In the air with the wings spread the key
//! turns the wingsuit instead, so nothing drops there.

use bevy::prelude::*;

use super::{Shed, Thing, shed_slot};
use crate::craft::pack::{Pack, SlotEntry, Stack};
use crate::gear::Gear;
use crate::player::local;
use crate::settings::{Persistent, Settings};
use crate::sim::PlayerId;

/// The keys that, held with the drop key, drop the whole stack.
pub const WHOLE: [KeyCode; 2] = [KeyCode::ControlLeft, KeyCode::ControlRight];

/// Lets go of one unit of the stack at grid `slot` into `shed`, or of the whole entry when it is a
/// tool, a gun or a stack of one. Worn armour stays on.
pub fn shed_one(pack: &mut Pack, shed: &mut Shed, slot: usize) {
    pack.ensure_grid();
    let Some(Some(SlotEntry::Stack {
        stuff,
        material,
        count,
    })) = pack.grid.get_mut(slot)
    else {
        return shed_slot(pack, shed, slot);
    };
    if *count <= 1 {
        return shed_slot(pack, shed, slot);
    }
    *count -= 1;
    let (stuff, material) = (*stuff, *material);
    let mass = stuff.unit_mass();
    shed.0.push(Thing::Heap(Stack {
        stuff,
        material,
        mass,
    }));
    pack.sync_views();
}

/// Lets go of the held hotbar slot: the whole of it when `whole`, else one of it.
pub fn drop_held(pack: &mut Pack, shed: &mut Shed, whole: bool) {
    let slot = pack.bar.held;
    match whole {
        true => shed_slot(pack, shed, slot),
        false => shed_one(pack, shed, slot),
    }
}

/// Run condition: the local robot's wings are not spread, so the drop and the pack keys act
/// rather than turn the wingsuit.
pub fn grounded(bodies: Query<(&PlayerId, &Gear)>) -> bool {
    let gear = local(bodies.iter().map(|(id, gear)| (*id, gear)));
    !gear.is_some_and(|gear| gear.state.mode.winged())
}

/// Drops the held item when the drop key is pressed, the whole stack with Ctrl held.
pub(super) fn toss(
    (keys, settings): (Res<ButtonInput<KeyCode>>, Res<Persistent<Settings>>),
    (mut pack, mut shed): (ResMut<Pack>, ResMut<Shed>),
) {
    if keys.just_pressed(settings.controls.keys.drop) && pack.held_entry().is_some() {
        drop_held(&mut pack, &mut shed, keys.any_pressed(WHOLE));
    }
}
