//! The robots of the other players: a puppet of the shared robot look each, posed from the
//! blend of its two records around now, laying trails of its own. A robot seated in a ship
//! sits in its seat of the hull that stands for that ship here, the pilot seat or the passenger
//! seat, carried by the hull instead of placed; it stands up where its records put it. Seated
//! in a ship not drawn here, it is hidden.

use std::collections::HashMap;

use avian3d::prelude::ColliderDisabled;
use bevy::prelude::*;

use super::seat::Cabins;
use super::{Eye, Sight, drop_puppet, seen, shown, visible};
use crate::avatar::{self, AvatarPose, Marked, Mode, Stock};
use crate::gear::Wake;
use crate::net::state::Remote;
use crate::net::state::robot::blend;
use crate::net::state::track::{Remotes, Track};
use crate::player::puppet_body;
use crate::screens::Screen;
use crate::sim::PlayerId;
use crate::space::Placed;
use abstractions_net::wire::{RobotBody, Seat, ShipBody};

/// The robot puppets.
type Puppets<'w, 's> = Query<
    'w,
    's,
    (
        Option<&'static mut Placed>,
        &'static mut AvatarPose,
        &'static mut Visibility,
        Option<&'static ChildOf>,
        Has<ColliderDisabled>,
    ),
    With<Remote>,
>;

/// The ship a robot may sit in: the hull that stands for it here when one is drawn, whether
/// its player has a ship to sit in at all, and the seat it holds there.
type Ride = (Option<Entity>, bool, Seat);

/// What spawning a robot puppet needs.
type Spawner<'w, 's> = (Commands<'w, 's>, Stock<'w>, Res<'w, avatar::Looks>);

/// Spawns the puppet of a robot at `placed`, solid as a robot standing there, and returns it.
fn spawn((commands, stock, looks): &mut Spawner, eye: &Eye, placed: Placed) -> Entity {
    let root = avatar::puppet(commands, stock, looks, None);
    let (at, _) = seen(eye, &placed);
    let marks = (Remote, placed, at, DespawnOnEnter(Screen::Title));
    let wake = (Marked::default(), Wake::default());
    commands
        .entity(root)
        .insert((Name::new("Remote robot"), marks, wake, puppet_body()));
    root
}

/// Sits the robot `entity`, which hangs from `parent`, in the seat `anchor` of a hull. Its
/// pose is no longer placed: the hull carries it.
fn sit(commands: &mut Commands, entity: Entity, anchor: Entity, parent: Option<Entity>) {
    if parent != Some(anchor) {
        let at = (ChildOf(anchor), Transform::IDENTITY);
        commands.entity(entity).remove::<Placed>().insert(at);
    }
}

/// Stands the robot `entity` up at `placed`, out of the seat it sat in when `sitting`.
fn stand(
    commands: &mut Commands,
    entity: Entity,
    (at, sitting): (Option<Mut<Placed>>, bool),
    placed: Placed,
) {
    match at {
        Some(mut at) if !sitting => *at = placed,
        _ => {
            commands.entity(entity).remove::<ChildOf>().insert(placed);
        }
    }
}

/// Makes the robot `entity` solid when it stands, and lets everything through it while it is
/// `seated`: its ship is the solid there. `loose` tells whether it lets everything through now.
fn firm(commands: &mut Commands, entity: Entity, loose: bool, seated: bool) {
    match (loose, seated) {
        (false, true) => {
            commands.entity(entity).insert(ColliderDisabled);
        }
        (true, false) => {
            commands.entity(entity).remove::<ColliderDisabled>();
        }
        _ => {}
    }
}

/// Draws one robot of `track`, which may sit in the ship of `ride`.
fn draw(
    (spawner, puppets, cabins): (&mut Spawner, &mut Puppets, &mut Cabins),
    sight: &mut Sight,
    eye: &Eye,
    track: &mut Track<RobotBody>,
    (hull, aboard, seat): Ride,
) {
    let Some((view, placed)) = sight.locate(track, eye) else {
        return;
    };
    let Some(entity) = track.puppet else {
        track.puppet = Some(spawn(spawner, eye, placed));
        return;
    };
    let Ok((at, mut pose, mut shown, parent, loose)) = puppets.get_mut(entity) else {
        track.puppet = None;
        return;
    };
    *pose = blend(&view, &mut track.stride);
    let seated = pose.mode == Mode::Seated;
    firm(&mut spawner.0, entity, loose, seated);
    let parent = parent.map(ChildOf::parent);
    let anchor = hull
        .filter(|_| seated)
        .and_then(|hull| cabins.sit(hull, seat));
    match anchor {
        Some(anchor) => sit(&mut spawner.0, entity, anchor, parent),
        None => stand(&mut spawner.0, entity, (at, parent.is_some()), placed),
    }
    let (_, far) = seen(eye, &placed);
    shown.set_if_neq(visible(far, aboard && seated && anchor.is_none()));
}

/// Returns the ship `player` may sit in, among the `seats` the server told and the `ships`
/// kept: the one it holds a seat of, else its own, in the pilot seat.
fn ride(
    cabins: &Cabins,
    seats: Option<(PlayerId, Seat)>,
    ships: &HashMap<PlayerId, Track<ShipBody>>,
    player: PlayerId,
) -> Ride {
    let (owner, seat) = seats.unwrap_or((player, Seat::Pilot));
    let hull = cabins.hull(ships, owner);
    (hull, hull.is_some() || ships.contains_key(&owner), seat)
}

/// Draws the robot of every other player at the body this player is at, and takes away the
/// puppets of the others. `order` is the list of the players, kept between frames.
pub fn robots(
    mut spawner: Spawner,
    mut sight: Sight,
    mut remotes: ResMut<Remotes>,
    (mut puppets, mut cabins): (Puppets, Cabins),
    mut order: Local<Vec<PlayerId>>,
) {
    let Some(eye) = sight.eye() else {
        return;
    };
    cabins.sweep();
    order.clear();
    order.extend(remotes.robots.keys().copied());
    for &player in order.iter() {
        let seats = remotes.seat_of(player);
        let Remotes { robots, ships, .. } = &mut *remotes;
        let Some(track) = robots.get_mut(&player) else {
            continue;
        };
        if !shown(track.frame, eye.body) {
            drop_puppet(&mut spawner.0, track);
            continue;
        }
        let berth = ride(&cabins, seats, ships, player);
        let parts = (&mut spawner, &mut puppets, &mut cabins);
        draw(parts, &mut sight, &eye, track, berth);
    }
}
