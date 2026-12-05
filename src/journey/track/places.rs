//! Deeds of places and of company: the worlds walked on, the map, pins, the autopilot and other
//! players.

use bevy::prelude::*;

use super::note;
use super::worlds::classed;
use crate::computer::RouteStatus;
use crate::journey::deed::Deed;
use crate::journey::progress::Progress;
use crate::map::Places;
use crate::net::{Link, Players, Session};
use crate::space::{Anchor, Frame, Location, Travel};
use crate::universe::Universe;

/// Records the world the robot walks on, once per world, and the class of its ground.
pub(super) fn walk(
    location: Res<Location>,
    anchor: Option<Res<Anchor>>,
    universe: Option<Res<Universe>>,
    mut progress: ResMut<Progress>,
) {
    let (Some(anchor), Some(universe)) = (anchor, universe) else {
        return;
    };
    let on = location.travel == Travel::OnFoot && anchor.frame == Frame::Surface(location.body);
    if on && !progress.walked.contains(&location.body) {
        progress.walk(location.body, universe.home());
        classed(&mut progress, &universe, location.body);
    }
}

/// Marks that the map was opened.
pub(super) fn map(mut progress: ResMut<Progress>) {
    note(&mut progress, Deed::Map, 1);
}

/// Marks that the player has a pin.
pub(super) fn pins(places: Option<Res<Places>>, mut progress: ResMut<Progress>) {
    if places.is_some_and(|places| !places.pins.is_empty()) {
        note(&mut progress, Deed::Pin, 1);
    }
}

/// Returns true when `status` says the autopilot flies a course.
pub fn flown(status: RouteStatus) -> bool {
    !matches!(status, RouteStatus::Idle | RouteStatus::Blocked(_))
}

/// Marks that the autopilot flew a course.
pub(super) fn course(status: Res<RouteStatus>, mut progress: ResMut<Progress>) {
    if flown(*status) {
        note(&mut progress, Deed::Course, 1);
    }
}

/// Returns how many players are in the world, this one included: the others of `players`, whose
/// list may or may not hold this player `you`, and one more.
pub fn company(players: &[(u32, String)], you: Option<u32>) -> u32 {
    let others = players.iter().filter(|(id, _)| Some(*id) != you).count();
    others as u32 + 1
}

/// Marks a world other players can join, and raises how many play in it.
pub(super) fn session(
    session: Option<Res<Session>>,
    players: Option<Res<Players>>,
    link: Option<Res<Link>>,
    mut progress: ResMut<Progress>,
) {
    if !session.is_some_and(|session| session.shared()) {
        return;
    }
    note(&mut progress, Deed::Shared, 1);
    let you = link.and_then(|link| link.you).map(|you| you.0);
    let count = players.map_or(1, |players| company(&players.0, you));
    note(&mut progress, Deed::Company, count);
}
