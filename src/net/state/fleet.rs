//! Client-side systems synchronizing shared ship seats, boarding/leaving requests and yield state.

use abstractions_net::wire::{ClientMsg, ServerMsg, ShipAct};
use avian3d::prelude::ColliderDisabled;
use bevy::ecs::system::SystemParam;
use bevy::prelude::*;

use super::Remote;
use super::bodies::Bodies;
use super::fleet_seats::{Parts, apply_event, hand_over};
use super::fleet_sync::Context;
use super::track::Remotes;
use crate::net::link::{FromServer, Link};
use crate::player::Player;
use crate::ship::cockpit::Cockpit;
use crate::ship::{Fleet, Ship};
use crate::sim::PlayerId;
use crate::space::{Anchor, Clock, Location, Placed, Travel};
use crate::universe::Universe;

/// Distance in metres within which a player on foot can board a parked remote ship.
const BOARD_RANGE: f32 = 7.0;

/// Ambient scene data needed by `hear` to convert remote ships and detect nearby hatches.
#[derive(SystemParam)]
pub struct Scene<'w, 's> {
    /// Active universe specification.
    universe: Option<Res<'w, Universe>>,
    /// Current render anchor.
    anchor: Option<Res<'w, Anchor>>,
    /// Player planet and travel state.
    location: Option<Res<'w, Location>>,
    /// Universe clock in seconds.
    clock: Res<'w, Clock>,
    /// Local ship state, when spawned.
    local_ship: Query<'w, 's, &'static Ship>,
    /// Local player body transform.
    player: Query<'w, 's, &'static Transform, With<Player>>,
    /// Remote entity transforms and planet-frame poses.
    remote_placed: Query<'w, 's, &'static Placed, With<Remote>>,
}

/// The landed remote ships within [`BOARD_RANGE`] of a player on foot.
#[derive(Debug, Default, Clone, Copy, PartialEq)]
struct Near {
    /// The nearest one with a free seat: its owner id, and whether its pilot seat is taken.
    open: Option<(PlayerId, bool)>,
    /// Whether one of them has both seats taken.
    full: bool,
}

/// Returns the landed remote ships within [`BOARD_RANGE`] when on foot: the nearest with a free
/// seat, and whether one is full.
fn nearest_remote(remotes: &Remotes, scene: &Scene) -> Option<Near> {
    let anchor = scene.anchor.as_deref()?;
    let travel = scene.location.as_deref().map(|l| l.travel)?;
    if travel != Travel::OnFoot {
        return None;
    }
    let body_pos = scene.player.single().ok()?.translation;
    let (mut best, mut near) = (BOARD_RANGE, Near::default());
    for (&ship_id, track) in remotes.ships.iter().filter(|(_, t)| t.latest.landed) {
        let Some(placed) = track.puppet.and_then(|e| scene.remote_placed.get(e).ok()) else {
            continue;
        };
        let dist = body_pos.distance(anchor.to_render(placed.pos));
        let crewed = remotes.pilots.contains_key(&ship_id);
        let full = crewed && remotes.passengers.contains_key(&ship_id);
        near.full |= full && dist < BOARD_RANGE;
        if !full && dist < best {
            (best, near.open) = (dist, Some((ship_id, crewed)));
        }
    }
    Some(near)
}

/// Writes what a player on foot or a passenger may do about the seats: the remote ship in
/// reach and the seat it offers, and whether the pilot seat of the ship ridden is empty.
fn offer(fleet: &mut Fleet, remotes: &Remotes, scene: &Scene) {
    let near = nearest_remote(remotes, scene).unwrap_or_default();
    let riding = fleet.riding;
    fleet.near_remote = near.open.map(|(ship, _)| ship);
    fleet.near_crewed = near.open.is_some_and(|(_, crewed)| crewed);
    fleet.near_full = near.full && near.open.is_none();
    fleet.helm_free = riding.is_some_and(|ship| !remotes.pilots.contains_key(&ship));
}

/// Takes the ship of this player once per session, asking the server for its seat when the player
/// is `seated` in it, or gives it up again when another player flies it: the seats listed at the
/// welcome handed it over, but the start of the world reset the fleet after them.
fn join(fleet: &mut Fleet, link: &mut Link, parts: Parts, seated: bool, ctx: &Context) {
    let Some(you) = link.you.filter(|you| fleet.joined != Some(*you)) else {
        return;
    };
    fleet.joined = Some(you);
    (fleet.active, fleet.riding) = (Some(you), None);
    fleet.yield_local = false;
    if parts.1.pilot_of(you).is_some_and(|pilot| pilot != you) {
        hand_over(you, parts, fleet, ctx);
    }
    if seated {
        link.send(ClientMsg::Ship(ShipAct::Board(you)));
    }
}

/// Applies incoming server ship pilot events, syncs session start and finds nearby remote ships.
pub fn hear(
    mut commands: Commands,
    (mut link, mut remotes, mut bodies): (ResMut<Link>, ResMut<Remotes>, ResMut<Bodies>),
    mut fleet: Option<ResMut<Fleet>>,
    mut from: MessageReader<FromServer>,
    scene: Scene,
) {
    let ctx = Context {
        you: link.you,
        local_ship: scene.local_ship.single().ok(),
        anchor_frame: scene.anchor.as_deref().map(|a| a.frame),
        universe: scene.universe.as_deref(),
        clock: scene.clock.seconds,
        local: link.now(),
    };
    if let Some(fleet) = fleet.as_deref_mut() {
        fleet.online = true;
        let seated = scene
            .location
            .as_deref()
            .is_some_and(|l| l.travel == Travel::InShip);
        let parts = (&mut commands, remotes.as_mut(), bodies.as_mut());
        join(fleet, link.as_mut(), parts, seated, &ctx);
    }
    for FromServer(msg) in from.read() {
        if let ServerMsg::Ship(event) = msg {
            let parts = (&mut commands, remotes.as_mut(), bodies.as_mut());
            apply_event(event, parts, fleet.as_deref_mut(), &ctx);
        }
    }
    if let Some(fleet) = fleet.as_deref_mut() {
        offer(fleet, &remotes, &scene);
    }
}

/// Sends queued `Board` and `Leave` acts placed by `ship::board::board` in the same frame.
pub fn act(mut link: ResMut<Link>, mut fleet: Option<ResMut<Fleet>>) {
    let Some(fleet) = fleet.as_deref_mut() else {
        return;
    };
    if let Some(ship) = fleet.pending_board.take() {
        link.send(ClientMsg::Ship(ShipAct::Board(ship)));
    }
    if let Some(ship) = fleet.pending_leave.take() {
        link.send(ClientMsg::Ship(ShipAct::Leave(ship)));
    }
}

/// Resets shared fleet state, restores local ship visibility/collider and empties its seats of
/// the other players when leaving a session. The player at this machine is seated again by the
/// ship itself.
pub fn reset(
    mut commands: Commands,
    mut remotes: ResMut<Remotes>,
    mut fleet: Option<ResMut<Fleet>>,
    mut ships: Query<(Entity, &mut Visibility, Option<&mut Cockpit>), With<Ship>>,
) {
    if !(remotes.pilots.is_empty() && remotes.passengers.is_empty()) {
        remotes.vacate(None);
    }
    if let Some(fleet) = fleet.as_deref_mut().filter(|f| f.online) {
        *fleet = Fleet::default();
        if let Ok((entity, mut vis, cockpit)) = ships.single_mut() {
            *vis = Visibility::Inherited;
            commands.entity(entity).remove::<ColliderDisabled>();
            if let Some(mut cockpit) = cockpit {
                (cockpit.pilot, cockpit.passenger) = (None, None);
            }
        }
    }
}
