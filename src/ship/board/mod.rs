//! Boarding: taking a seat of the landed ship and stepping out beside its hatch. A ship left in
//! the air, as after a lost connection, is boarded from the ground at any distance, with an empty
//! hand.

mod crew;
mod fleet;
mod hatch;
mod spot;
#[cfg(test)]
mod tests_aim;

pub use fleet::{BoardGrant, Fleet, SwapShip, piloting};
pub use hatch::{Hatch, aimable, near_hatch};

use avian3d::prelude::ColliderDisabled;
use bevy::ecs::system::SystemParam;
use bevy::math::DVec3;
use bevy::prelude::*;

use self::crew::Berth;
use super::ShipEvent;
use super::body::Ship;
use super::deck::grounded;
use super::hold::idle;
use super::pilot::Autopilot;
use super::sky::Skies;
use crate::computer::Computer;
use crate::craft::Pack;
use crate::player::{Aimed, EYE_OFFSET, Floor, Interact, Player, Verb, place, seat};
use crate::render::GameCamera;
use crate::settings::{Persistent, Settings};
use crate::space::{Anchor, Location, Placed, Travel};
use crate::world::Terrain;

/// Distance in metres from the hull centre within which the player can board.
const BOARD_RANGE: f32 = 7.0;

/// Filter of the player body, which is not the camera.
type OnlyBody = (With<Player>, Without<GameCamera>);

/// Filter of the camera, a child of the player body.
type OnlyEyes = (With<GameCamera>, Without<Player>);

/// What boarding reads and writes besides the bodies.
#[derive(SystemParam)]
pub struct Dock<'w, 's> {
    /// Keyboard state.
    keys: Res<'w, ButtonInput<KeyCode>>,
    /// Bindings.
    settings: Res<'w, Persistent<Settings>>,
    /// The render anchor.
    pub(super) anchor: Res<'w, Anchor>,
    /// What surrounds the ship.
    pub(super) skies: Res<'w, Skies>,
    /// Where the player is and how the player travels.
    location: ResMut<'w, Location>,
    /// Where boarding and leaving are announced.
    events: MessageWriter<'w, ShipEvent>,
    /// Whether the player stands at the hatch.
    hatch: ResMut<'w, Hatch>,
    /// Whether the board computer is open.
    computer: Option<Res<'w, State<Computer>>>,
    /// The route the ship flies, dropped when the pilot leaves.
    autopilot: ResMut<'w, Autopilot>,
    /// The ground colliders beside the hatch.
    pub(super) floor: Floor<'w, 's>,
    /// Where the feet went down beside the hatch on the last frame leaving was offered, in the
    /// frame of the anchor: the spot a press acts on when this frame finds none.
    spot: Local<'s, Option<DVec3>>,
    /// The action the right mouse button does this frame, which boarding and leaving are offered to.
    interact: ResMut<'w, Interact>,
    /// The terrain of the planet, whose drawn ground the feet go down on before its collider loads.
    pub(super) terrain: Option<Res<'w, Terrain>>,
    /// Online fleet ownership and boarding handshake state.
    fleet: Option<ResMut<'w, Fleet>>,
    /// The thing the robot aims at: the local ship is boarded only while it is aimed at.
    aim: Res<'w, Aimed>,
    /// What the hand holds: a ship left in the air is boarded only while the hand holds nothing
    /// that takes the right mouse button.
    pack: Option<Res<'w, Pack>>,
}

/// Returns true when the player on foot stands close enough to the landed ship to board it.
fn in_reach(dock: &Dock, ship: &Ship, placed: &Placed, body: Vec3) -> bool {
    let here = dock.anchor.frame == ship.frame;
    let near = body.distance(dock.anchor.to_render(placed.pos)) < BOARD_RANGE;
    ship.landed && here && near && dock.location.travel == Travel::OnFoot
}

/// Switches the collider of a seated player body off when it is still on, as after a load.
pub fn reseat(
    mut commands: Commands,
    bodies: Query<Entity, (With<Player>, Without<ColliderDisabled>)>,
) {
    if !bodies.is_empty() {
        commands.queue(|world: &mut World| seat(world, true));
    }
}

/// The ship entity and the parts of it a grant writes, each touched only when it changes.
type Hull<'a, 'w> = (
    Entity,
    &'a mut Mut<'w, Ship>,
    &'a mut Mut<'w, Placed>,
    &'a mut Mut<'w, Visibility>,
);

/// Hides the copy of the ship when someone else took it over, and seats the player when the
/// server granted a seat. Returns true when a grant was applied, which ends the frame of boarding.
fn settle(dock: &mut Dock, commands: &mut Commands, (entity, ship, placed, vis): Hull) -> bool {
    let fleet = dock.fleet.as_deref_mut();
    if fleet.is_some_and(|fleet| std::mem::take(&mut fleet.yield_local)) {
        **vis = Visibility::Hidden;
        commands.entity(entity).insert(ColliderDisabled);
    }
    let Some(grant) = dock.fleet.as_deref_mut().and_then(|f| f.granted.take()) else {
        return false;
    };
    let parts = (entity, &mut **ship, &mut **placed, &mut **vis);
    crew::apply_grant(grant, dock, commands, parts);
    true
}

/// Seats the player near a landed ship on the right mouse button, and on the same button puts the
/// player back on the ground beside the hatch, with the motors stopped and the autopilot off.
/// In a session the server gives the seat: the pilot seat, or the passenger seat of a ship that
/// has a pilot.
pub fn board(
    mut dock: Dock,
    mut commands: Commands,
    ship: Single<(Entity, &mut Ship, &mut Placed, &mut Visibility)>,
    player: Single<&Transform, OnlyBody>,
    mut eyes: Single<&mut Transform, OnlyEyes>,
) {
    let (entity, mut ship, mut placed, mut vis) = ship.into_inner();
    let parts = (entity, &mut ship, &mut placed, &mut vis);
    if settle(&mut dock, &mut commands, parts) {
        return;
    }
    let busy = dock
        .computer
        .as_deref()
        .is_some_and(|state| *state.get() == Computer::Open);
    let docked = ship.landed && grounded(dock.skies.planet());
    let owned = dock
        .fleet
        .as_deref()
        .is_none_or(|f| !f.online || f.active.is_some());
    let near_local = owned && docked && in_reach(&dock, &ship, &placed, player.translation);
    if dock.location.travel == Travel::OnFoot {
        let local = hatch::hail(&dock, (&ship, entity), near_local, owned).filter(|_| !busy);
        embark(&mut dock, &mut commands, local, busy);
        return;
    }
    if !busy {
        crew::take_helm(&mut dock);
    }
    if busy || !docked || dock.anchor.frame != ship.frame {
        dock.hatch.set_if_neq(Hatch::near(near_local));
        *dock.spot = None;
        return;
    }
    let parts = (&mut *ship, &*placed);
    disembark(&mut dock, &mut commands, parts, &mut eyes, near_local);
}

/// Offers leaving to the pilot of the landed ship while the ground beside the hatch is ready.
fn disembark(
    dock: &mut Dock,
    commands: &mut Commands,
    (ship, placed): (&mut Ship, &Placed),
    eyes: &mut Transform,
    near: bool,
) {
    let feet = dock.step_out(placed);
    dock.hatch.set_if_neq(Hatch {
        waiting: feet.is_none(),
        ..Hatch::near(near)
    });
    let here = feet.map(|feet| dock.anchor.to_frame(feet));
    let spot = here.or(*dock.spot);
    *dock.spot = here;
    let free = dock.fleet.as_deref().is_some_and(|fleet| fleet.helm_free);
    if here.is_some() {
        dock.interact
            .offer(Verb::Leave, if free { "helm" } else { "" });
    }
    let pressed = dock.interact.pressed(Verb::Leave);
    if let Some(spot) = spot.filter(|_| pressed) {
        let feet = dock.anchor.to_render(spot);
        leave(dock, commands, (ship, placed), (eyes, feet));
    }
}

/// Offers boarding to the player on foot: the `local` ship in reach once aimed at, else in a
/// session the remote ship in reach, unless the board computer is open and the player `busy`. It
/// seats the player at once out of a session, and asks the server for a seat in one. At a ship
/// whose two seats are taken it only says so. The hatch reads near the local ship aimed at or not,
/// and no spot to step out at is kept. `local` is true once the ship is aimed at or adrift.
fn embark(dock: &mut Dock, commands: &mut Commands, local: Option<bool>, busy: bool) {
    *dock.spot = None;
    let near_local = local.is_some();
    let fleet = dock.fleet.as_deref();
    let berth = fleet.map_or_else(Berth::default, |fleet| fleet.berth(near_local));
    let near = near_local || (!busy && berth.online && berth.target.is_some());
    dock.hatch.set_if_neq(Hatch {
        full: !near && !busy && berth.full,
        ..Hatch::near(near)
    });
    if !near || local == Some(false) {
        return;
    }
    dock.interact.offer(Verb::Board, berth.seat);
    if !dock.interact.pressed(Verb::Board) {
        return;
    }
    if berth.online {
        if let Some(fleet) = dock.fleet.as_deref_mut() {
            fleet.pending_board = berth.target;
        }
        return;
    }
    dock.location.travel = Travel::InShip;
    commands.queue(|world: &mut World| seat(world, true));
    dock.events.write(ShipEvent::Boarded);
}

/// Puts the player with its feet at the render position `feet` beside the hatch, with the motors
/// stopped and the autopilot off, and queues a server leave notification when online.
fn leave(
    dock: &mut Dock,
    commands: &mut Commands,
    (ship, placed): (&mut Ship, &Placed),
    (eyes, feet): (&mut Transform, Vec3),
) {
    let toward = dock.anchor.rotation_to_render(placed.rot) * Vec3::NEG_Z;
    dock.location.travel = Travel::OnFoot;
    idle(ship);
    dock.autopilot.cancel();
    *eyes = Transform::from_xyz(0.0, EYE_OFFSET, 0.0);
    commands.queue(move |world: &mut World| {
        place(world, feet, toward);
        seat(world, false);
    });
    if let Some(fleet) = dock.fleet.as_deref_mut().filter(|f| f.online) {
        fleet.stepped_out();
    }
    dock.events.write(ShipEvent::Left);
}
