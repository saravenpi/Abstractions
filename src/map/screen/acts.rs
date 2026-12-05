//! What each button of the detail panel does: opening the selected thing, flying to it,
//! dropping a pin, renaming and removing one.

use bevy::math::DVec3;
use bevy::prelude::*;

use super::actions::Doer;
use super::desk::Pick;
use super::offers::Kind;
use crate::computer::{Target, Typing};
use crate::map::geo::{from_chart, wrapped};
use crate::map::here;
use crate::map::level::Level;
use crate::map::nav::Place;
use crate::map::places::Places;
use crate::menus::{MarkerKind, MarkerPlace, Resolver};
use crate::net::SessionNotice;
use crate::saves::Pin;
use crate::universe::BodyId;

/// Commits Go on `pin`, the pin at `index`, for a player on the planet `here`: on the planet
/// of the pin it is the active pin, which the compass leads to and which counts as reached on
/// landing near it; from anywhere else the course is the planet, and no pin is active, so that
/// the course is done once the ship is in orbit and never waits for a spot on the surface.
/// Returns the course to set.
pub fn commit(
    places: &mut Places,
    (index, pin): (usize, &Pin),
    here: Option<BodyId>,
) -> Option<Target> {
    if here == Some(pin.body) {
        places.set_active(Some(index));
        return None;
    }
    places.set_active(None);
    Some(Target::Body(pin.body))
}

impl Doer<'_, '_> {
    /// Returns the selected pin and its index.
    fn pin(&self) -> Option<(usize, Pin)> {
        let index = self.places.selected?;
        Some((index, self.places.pins.get(index)?.clone()))
    }

    /// Shows the player at rank `index` among the friends: on the flat map of their planet,
    /// or the chart of their system when they are in space.
    fn friend(&mut self, index: usize) {
        let friends = self.marks.0.0.iter();
        let mut friends = friends.filter(|marker| marker.kind == MarkerKind::Friend);
        let Some(place) = friends.nth(index).map(|marker| marker.place) else {
            return;
        };
        let frame = self.marks.1.as_deref().map(|anchor| anchor.frame);
        match (Resolver::on(frame).on_ground(place), place) {
            (Some((body, at)), _) => self.nav.look(body, at),
            (None, MarkerPlace::Star(star, _)) => self.nav.enter(Place::System(star)),
            _ => {}
        }
    }

    /// Opens the selected thing: goes into a place of a chart, and shows a pin, a mark or a
    /// player on the flat map of the planet it is on.
    pub(super) fn open(&mut self) {
        match (self.kind(), self.nav.desk.pick) {
            (Kind::Body | Kind::Star | Kind::Galaxy, _) => {
                if let Some(target) = self.target() {
                    self.nav.enter(Place::of(target));
                }
            }
            (Kind::Pin, _) => {
                if let Some((_, pin)) = self.pin() {
                    self.nav.look(pin.body, DVec3::from_array(pin.dir));
                }
            }
            (Kind::Mark, Pick::Mark(mark)) => {
                if let Some((body, at)) = here::place(mark, &self.marks) {
                    self.nav.look(body, at);
                }
            }
            (Kind::Friend, Pick::Friend(index)) => self.friend(index),
            _ => {}
        }
    }

    /// Presses Go on the selected thing. A pin follows [`commit`]: on its planet it becomes
    /// the active pin and the map closes. Anything else is a place the ship flies to. A place
    /// the player is already at is no place to fly to, so Go is then for the course: it stops
    /// the route that is flown or starts the one that is set.
    pub(super) fn fly(&mut self) {
        let Some((index, pin)) = self.pin().filter(|_| self.kind() == Kind::Pin) else {
            let here = self.nav.board.here;
            let target = self
                .target()
                .filter(|target| !here.contains(&Some(*target)));
            self.go.press(target);
            return;
        };
        let here = self.marks.2.spot().map(|(body, _)| body);
        match commit(&mut self.places, (index, &pin), here) {
            Some(target) => self.go.press(Some(target)),
            None => self.go.close(),
        }
    }

    /// Drops a pin in the middle of the flat map of the planet shown, and says what happened.
    pub(super) fn drop_pin(&mut self) {
        let Level::Planet(body) = *self.nav.level else {
            return;
        };
        let lens = self.nav.surface.lens;
        let middle = lens.to_chart(0.5 * lens.frame());
        let Some(dir) = from_chart(wrapped(middle)) else {
            return;
        };
        let line = match self.places.drop(body, dir) {
            Some(index) => format!("{} placed", self.places.pins[index].name),
            None => "Pins full: remove one".to_string(),
        };
        self.notices.write(SessionNotice { line });
    }

    /// Starts typing the name of the selected pin. A search ends and clears, so Escape is
    /// left free to end the name.
    pub(super) fn rename(&mut self) {
        if let Some((index, pin)) = self.pin() {
            *self.typing = Typing::Name(index, pin.name);
            let board = &mut self.nav.board;
            if !board.filter.is_empty() {
                (board.filter, board.stale) = (String::new(), true);
            }
        }
    }

    /// Removes the selected pin.
    pub(super) fn remove(&mut self) {
        if let Some((index, _)) = self.pin() {
            self.places.remove(index);
            *self.typing = Typing::Off;
        }
    }
}

#[cfg(test)]
#[path = "acts_tests.rs"]
mod tests;
