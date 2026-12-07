//! Applying what the server says about ship seats: who sits where, the seat this player was
//! given, and the ship of this machine handed over or copied as a result.

use abstractions_net::wire::{Seat, ShipEvent, ShipPilot};
use bevy::prelude::*;

use super::bodies::Bodies;
use super::draw::drop_puppet;
use super::fleet_sync::{Context, extract_swap, seed_track};
use super::track::Remotes;
use crate::ship::{BoardGrant, Fleet};
use crate::sim::PlayerId;

/// What a seat event changes besides the fleet: the commands, the tracks and the bodies.
pub(super) type Parts<'a, 'w, 's> = (&'a mut Commands<'w, 's>, &'a mut Remotes, &'a mut Bodies);

/// Gives up the ship of this machine, `ship`, to the player who took its pilot seat: its state
/// becomes a track the records of that player move, and the local ship hides.
pub(super) fn hand_over(
    ship: PlayerId,
    (commands, remotes, bodies): Parts,
    fleet: &mut Fleet,
    ctx: &Context,
) {
    if let Some(local_ship) = ctx.local_ship {
        seed_track(ship, local_ship, (commands, remotes, bodies), ctx);
    }
    fleet.active = None;
    fleet.yield_local = true;
}

/// Seats this player at the controls of `ship`. A passenger of that ship moves forward and
/// keeps the copy it rode as the ship it now flies; otherwise the ship flown before becomes a
/// track and the state of `ship` is swapped into the local ship.
fn fly(ship: PlayerId, (commands, remotes, bodies): Parts, fleet: &mut Fleet, ctx: &Context) {
    let rode = fleet.riding.take() == Some(ship);
    fleet.helm_free = false;
    if !rode && fleet.active == Some(ship) {
        fleet.granted = Some(BoardGrant::Current(ship));
        return;
    }
    if rode {
        if let Some(mut track) = remotes.ships.remove(&ship) {
            drop_puppet(commands, &mut track);
        }
        fleet.active = Some(ship);
        fleet.yield_local = false;
        fleet.granted = Some(BoardGrant::Current(ship));
        return;
    }
    if let (Some(old), Some(local_ship)) = (fleet.active, ctx.local_ship) {
        seed_track(old, local_ship, (commands, remotes, bodies), ctx);
    }
    fleet.active = Some(ship);
    fleet.yield_local = false;
    let swapped = remotes.ships.remove(&ship).map(|mut track| {
        let swap = extract_swap(ship, &mut track, bodies, ctx);
        drop_puppet(commands, &mut track);
        BoardGrant::Remote(Box::new(swap))
    });
    fleet.granted = Some(swapped.unwrap_or(BoardGrant::Current(ship)));
}

/// Seats this player in the passenger seat of `ship`. The ship flown before becomes a track,
/// and the local ship becomes a copy of `ship`: its track stays, without a puppet, and moves
/// the copy from the records of its pilot.
fn ride(ship: PlayerId, (commands, remotes, bodies): Parts, fleet: &mut Fleet, ctx: &Context) {
    let old = fleet.active.filter(|old| *old != ship);
    if let (Some(old), Some(local_ship)) = (old, ctx.local_ship) {
        seed_track(old, local_ship, (commands, remotes, bodies), ctx);
    }
    fleet.active = None;
    fleet.riding = Some(ship);
    fleet.yield_local = false;
    let swapped = remotes.ships.get_mut(&ship).map(|track| {
        let swap = extract_swap(ship, track, bodies, ctx);
        drop_puppet(commands, track);
        BoardGrant::Remote(Box::new(swap))
    });
    fleet.granted = Some(swapped.unwrap_or(BoardGrant::Current(ship)));
}

/// Handles a seat of `ship` taken by `who`: this player is seated, or gives the ship it holds
/// up to another player who took its pilot seat. Another player in the passenger seat of the
/// ship of this machine changes nothing here.
fn boarded(
    (ship, who, seat): (PlayerId, PlayerId, Seat),
    parts: Parts,
    fleet: &mut Fleet,
    ctx: &Context,
) {
    let Some(you) = ctx.you else {
        return;
    };
    if who != you {
        if seat == Seat::Pilot && fleet.active == Some(ship) {
            hand_over(ship, parts, fleet, ctx);
        }
        return;
    }
    fleet.pending_board = None;
    match seat {
        Seat::Pilot => fly(ship, parts, fleet, ctx),
        Seat::Passenger => ride(ship, parts, fleet, ctx),
    }
}

/// Takes the seats of the whole session as the server lists them on joining, and gives the ship
/// of this player up when another player already flies it.
fn listed(
    list: &[ShipPilot],
    (commands, remotes, bodies): Parts,
    fleet: Option<&mut Fleet>,
    ctx: &Context,
) {
    remotes.vacate(None);
    for item in list {
        remotes.sit(item.ship, item.pilot, item.seat);
    }
    let flown = |you: &PlayerId| remotes.pilot_of(*you).is_some_and(|pilot| pilot != *you);
    let taken = ctx.you.filter(flown);
    if let Some((fleet, you)) = fleet.zip(taken).filter(|(f, you)| f.active == Some(*you)) {
        hand_over(you, (commands, remotes, bodies), fleet, ctx);
    }
}

/// Applies one server `ShipEvent` to `remotes` and optional `fleet`. The course of a ship is
/// taken by `net::crew`, its hold by `net::hold`.
pub(super) fn apply_event(
    event: &ShipEvent,
    (commands, remotes, bodies): Parts,
    fleet: Option<&mut Fleet>,
    ctx: &Context,
) {
    match event {
        ShipEvent::World(list) => listed(list, (commands, remotes, bodies), fleet, ctx),
        ShipEvent::Boarded { ship, pilot, seat } => {
            remotes.sit(*ship, *pilot, *seat);
            if let Some(fleet) = fleet {
                let parts = (commands, remotes, bodies);
                boarded((*ship, *pilot, *seat), parts, fleet, ctx);
            }
        }
        ShipEvent::Left { ship, pilot, seat } => remotes.stand(*ship, *pilot, *seat),
        ShipEvent::Denied(ship) => {
            if let Some(fleet) = fleet.filter(|f| f.pending_board == Some(*ship)) {
                fleet.pending_board = None;
            }
        }
        ShipEvent::Gone(ship) => {
            remotes.vacate(Some(*ship));
            if let Some(mut track) = remotes.ships.remove(ship) {
                drop_puppet(commands, &mut track);
            }
        }
        ShipEvent::Course { .. } | ShipEvent::Hold { .. } => {}
    }
}
