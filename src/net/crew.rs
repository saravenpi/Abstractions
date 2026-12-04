//! The course a crew shares. While two players sit in one ship, the course either of them sets
//! on the computer or the map becomes the course of the other, who is told who set it. The pilot
//! hands its course to the ship when it sits down; a passenger who boards takes the course the
//! ship has, which the server tells it with the seat.

use abstractions_net::wire::{ClientMsg, Course, ServerMsg, ShipAct, ShipEvent};
use bevy::prelude::*;

use super::link::{FromServer, Link, Receive};
use super::{Players, SessionNotice};
use crate::computer::{Destination, Target};
use crate::ship::{Fleet, ShipSet};
use crate::sim::PlayerId;
use crate::space::{Location, Travel};
use crate::universe::Universe;

/// A ship and the course its crew set, or nothing for no course.
pub type Plan = (PlayerId, Option<Target>);

/// The course this machine and its crew last agreed on, or nothing on foot.
#[derive(Resource, Debug, Default, Clone, Copy, PartialEq)]
pub struct Agreed(pub Option<Plan>);

/// Returns `target` as the wire carries it.
pub fn to_wire(target: Target) -> Course {
    match target {
        Target::Body(body) => Course::Body(body),
        Target::Star(star) => Course::Star(star),
        Target::Galaxy(galaxy) => Course::Galaxy(galaxy),
    }
}

/// Returns `course` as the computer holds it.
pub fn from_wire(course: Course) -> Target {
    match course {
        Course::Body(body) => Target::Body(body),
        Course::Star(star) => Target::Star(star),
        Course::Galaxy(galaxy) => Target::Galaxy(galaxy),
    }
}

/// Returns the ship this player sits in and whether it flies it, or nothing on foot.
fn seat(fleet: &Fleet, location: &Location) -> Option<(PlayerId, bool)> {
    if location.travel != Travel::InShip {
        return None;
    }
    let flown = fleet.active.map(|ship| (ship, true));
    flown.or(fleet.riding.map(|ship| (ship, false)))
}

/// Returns what the crew agrees on once this player, in `seat`, holds `course`, and the act
/// that tells the ship, if one is due. Nothing is told twice. A pilot who sits down tells its
/// course; a passenger who sits down tells nothing and waits for the course of the ship.
pub fn tell(
    agreed: Option<Plan>,
    seat: Option<(PlayerId, bool)>,
    course: Option<Target>,
) -> (Option<Plan>, Option<ShipAct>) {
    let Some((ship, pilot)) = seat else {
        return (None, None);
    };
    let now = (ship, course);
    if agreed == Some(now) {
        return (agreed, None);
    }
    let boarded = agreed.is_none_or(|(was, _)| was != ship);
    if boarded && !pilot {
        return (Some(now), None);
    }
    (Some(now), Some(ShipAct::Course(ship, course.map(to_wire))))
}

/// Returns the line that tells the player that `name` set the course to `course`.
fn said(name: &str, course: Option<Target>, universe: Option<&Universe>) -> String {
    let place = course
        .zip(universe)
        .map(|(target, universe)| target.name(universe));
    match place {
        Some(place) => format!("{name} set the course to {place}"),
        None => format!("{name} cleared the course"),
    }
}

/// What a course heard from the crew changes: the course, what the crew agrees on, and the
/// line that tells the player.
type Heard<'w> = (
    ResMut<'w, Destination>,
    ResMut<'w, Agreed>,
    MessageWriter<'w, SessionNotice>,
);

/// Takes the course a crewmate set for the ship this player sits in or flies as its own, and
/// tells the player who set it.
pub fn hear(
    mut from: MessageReader<FromServer>,
    (link, players, universe): (Res<Link>, Res<Players>, Option<Res<Universe>>),
    fleet: Option<Res<Fleet>>,
    (mut destination, mut agreed, mut notices): Heard,
) {
    for FromServer(msg) in from.read() {
        let ServerMsg::Ship(ShipEvent::Course { ship, by, course }) = msg else {
            continue;
        };
        let ours = |fleet: &Res<Fleet>| [fleet.active, fleet.riding].contains(&Some(*ship));
        if link.you == Some(*by) || !fleet.as_ref().is_some_and(ours) {
            continue;
        }
        let course = course.map(from_wire);
        destination.set_if_neq(Destination(course));
        agreed.0 = Some((*ship, course));
        let named = players.0.iter().find(|(id, _)| *id == by.0);
        let name = named.map_or("Your crewmate", |(_, name)| name.as_str());
        let line = said(name, course, universe.as_deref());
        notices.write(SessionNotice { line });
    }
}

/// Tells the ship this player sits in the course it set, when [`tell`] says one is due.
pub fn send(
    mut link: ResMut<Link>,
    mut agreed: ResMut<Agreed>,
    destination: Option<Res<Destination>>,
    (fleet, location): (Option<Res<Fleet>>, Option<Res<Location>>),
) {
    let sat = fleet.as_deref().zip(location.as_deref());
    let course = destination.as_deref().and_then(|destination| destination.0);
    let (now, act) = tell(agreed.0, sat.and_then(|(f, l)| seat(f, l)), course);
    agreed.set_if_neq(Agreed(now));
    if let Some(act) = act {
        link.send(ClientMsg::Ship(act));
    }
}

/// Registers the shared course: heard once the seats of the frame are known, then told, while
/// linked.
pub fn plugin(app: &mut App) {
    app.init_resource::<Agreed>().add_systems(
        Update,
        (hear.run_if(resource_exists::<Destination>), send)
            .chain()
            .after(Receive)
            .after(ShipSet::Input)
            .run_if(resource_exists::<Link>),
    );
}
