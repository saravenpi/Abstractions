//! The collector of the ship: as the magnet of the pack draws heaps into the robot, it draws the
//! loose heaps within its reach into the hold, the freed stone of the mining laser first among
//! them. Each heap flies in over [`REEL`] seconds and goes into the cargo slots the hold has open,
//! as much as they take; what finds no room stays on the ground. The hold weighs what it took.
//!
//! In a session the server grants each heap once, as it grants a take into a pack, and the grant
//! waits in `Ground::hauled` until it is stowed. Heaps are taken one at a time, [`GAP`] seconds
//! apart, so the hold the server keeps has told every slot before the next heap counts its room.

use bevy::prelude::*;

use super::current;
use super::laser::collecting;
use crate::craft::chest::hold::Holds;
use crate::craft::chest::{ChestWorld, haul};
use crate::craft::fit::tune::COLLECTOR_REACH;
use crate::craft::ground::{Ground, Lies, Spill, Thing, thing};
use crate::craft::pack::Stack;
use crate::screens::{in_control, playing};
use crate::ship::ShipSet;
use crate::ship::board::Fleet;
use crate::ship::body::Ship;
use crate::space::{Anchor, Clock, Placed};

/// Seconds a heap takes to fly into the hold once the collector draws it.
const REEL: f32 = 0.6;

/// Least seconds between two heaps stowed.
const GAP: f64 = 1.0;

/// A heap on its way into the hold: the seconds of its flight left.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct Reeled(pub f32);

/// The heaps drawn on the ground, with their flight once drawn in.
type Heaps<'w, 's> = Query<
    'w,
    's,
    (
        Entity,
        &'static Lies,
        &'static mut Transform,
        Option<&'static mut Reeled>,
    ),
>;

/// Where the hold and the ship are: the chests of the world, which hold is whose, the seat of the
/// player and where the ship is drawn.
type Hold<'w, 's> = (
    ResMut<'w, ChestWorld>,
    Res<'w, Holds>,
    Option<Res<'w, Fleet>>,
    Query<'w, 's, &'static Placed, With<Ship>>,
    Res<'w, Anchor>,
);

/// Returns the heap of the ground `id` and the kilograms of it the hold `hold` takes.
fn wanted(ground: &Ground, world: &ChestWorld, (hold, id): (u64, u64)) -> Option<(Stack, f32)> {
    let Thing::Heap(stack) = thing(ground.pile.get(id)?)? else {
        return None;
    };
    let room = haul::takes(world, hold, &stack);
    (room > 0.0).then_some((stack, room))
}

/// Returns true when the heap `lies` at `at` is ready to draw in at universe time `now`, within
/// reach of the ship at `ship`, and the hold `hold` has room for it.
fn ready(
    ground: &Ground,
    world: &ChestWorld,
    (hold, lies): (u64, &Lies),
    (now, at, ship): (f64, Vec3, Vec3),
) -> bool {
    let near = at.distance(ship) <= COLLECTOR_REACH;
    let lying = ground
        .pile
        .get(lies.id)
        .is_some_and(|lying| lying.ready(now));
    near && lying && wanted(ground, world, (hold, lies.id)).is_some()
}

/// Stows `stack` in the hold `hold`, and spills what finds no room back at `at`.
fn stow(
    world: &mut ChestWorld,
    (hold, stack): (u64, Stack),
    at: Vec3,
    spills: &mut MessageWriter<Spill>,
) {
    let left = haul::stow(world, hold, &stack);
    if left > 0.0 {
        spills.write(Spill {
            at,
            stack: Stack {
                mass: left,
                ..stack
            },
        });
    }
}

/// Flies the heap drawn at `shown` a step of `dt` seconds of its flight `reeled` toward the ship at
/// `ship`, and returns true once it arrives.
fn fly(shown: &mut Transform, reeled: &mut Reeled, (ship, dt): (Vec3, f32)) -> bool {
    let share = (dt / reeled.0.max(f32::EPSILON)).min(1.0);
    shown.translation = shown.translation.lerp(ship, share);
    reeled.0 -= dt;
    reeled.0 <= 0.0
}

/// Takes the heap `id` that flew in into the hold `hold` of the ship at `ship`, as much as it has
/// room for: at once alone, asked of the server in a session.
fn take(
    (ground, world): (&mut Ground, &mut ChestWorld),
    (hold, id): (u64, u64),
    ship: Vec3,
    spills: &mut MessageWriter<Spill>,
) {
    let Some((stack, room)) = wanted(ground, world, (hold, id)) else {
        return;
    };
    if let Some(got) = ground.haul(id, room) {
        let mass = got.mass;
        stow(world, (hold, Stack { mass, ..stack }), ship, spills);
    }
}

/// Draws a ready heap within reach into the hold, one at a time, flies it in and takes it as it
/// arrives.
fn reel(
    mut commands: Commands,
    mut heaps: Heaps,
    (mut world, holds, fleet, ships, anchor): Hold,
    (time, clock, mut ground): (Res<Time>, Res<Clock>, ResMut<Ground>),
    (mut spills, mut last): (MessageWriter<Spill>, Local<f64>),
) {
    let (Some(hold), Ok(placed)) = (current(&holds, fleet.as_deref()), ships.single()) else {
        return;
    };
    let ship = anchor.to_render(placed.pos);
    let flying = heaps.iter().any(|(_, _, _, reeled)| reeled.is_some());
    let idle = !flying && ground.asked.is_none() && clock.seconds - *last >= GAP;
    for (entity, lies, mut shown, reeled) in &mut heaps {
        let Some(mut reeled) = reeled else {
            let at = (clock.seconds, shown.translation, ship);
            if idle && ready(&ground, &world, (hold, lies), at) {
                commands.entity(entity).insert(Reeled(REEL));
                return;
            }
            continue;
        };
        if fly(&mut shown, &mut reeled, (ship, time.delta_secs())) {
            commands.entity(entity).despawn();
            *last = clock.seconds;
            take(
                (&mut *ground, &mut *world),
                (hold, lies.id),
                ship,
                &mut spills,
            );
        }
    }
}

/// Stows in the hold what the server granted the collector.
fn stow_granted(
    (mut world, holds, fleet, ships, anchor): Hold,
    mut ground: ResMut<Ground>,
    mut spills: MessageWriter<Spill>,
) {
    let (Some(hold), Ok(placed)) = (current(&holds, fleet.as_deref()), ships.single()) else {
        return;
    };
    let at = anchor.to_render(placed.pos);
    for got in std::mem::take(&mut ground.hauled) {
        if let Some(Thing::Heap(stack)) = thing(&got) {
            stow(&mut world, (hold, stack), at, &mut spills);
        }
    }
}

/// Registers the collector: it draws heaps in while the pilot is in control, and stows what the
/// server grants.
pub(super) fn plugin(app: &mut App) {
    let ready = resource_exists::<Holds>
        .and_then(resource_exists::<ChestWorld>)
        .and_then(resource_exists::<Clock>);
    app.add_systems(
        Update,
        (
            reel.run_if(
                in_control
                    .and_then(collecting)
                    .and_then(any_with_component::<Lies>),
            ),
            stow_granted.run_if(|ground: Res<Ground>| !ground.hauled.is_empty()),
        )
            .chain()
            .after(ShipSet::Place)
            .run_if(ready.and_then(playing).and_then(any_with_component::<Ship>)),
    );
}
