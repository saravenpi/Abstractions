//! What the panels of the map screen are written from, read in one place: the rows of the
//! level, the selection, the pins, the markers, the course and the seat.

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;

use super::desk::Desk;
use super::entries::Counts;
use super::offers::{Kind, kind};
use crate::computer::{Board, Destination, Line, RouteStatus, Target, Typing};
use crate::map::here;
use crate::map::level::Level;
use crate::map::places::Places;
use crate::menus::{Marker, MarkerKind};
use crate::net::Link;
use crate::saves::Pin;
use crate::settings::{Labels, Persistent, Settings};
use crate::ship::ShipTelemetry;
use crate::space::Location;
use crate::universe::{BodyId, PlanetSpec, Universe};

/// Everything the panels read.
#[derive(SystemParam)]
pub struct Source<'w, 's> {
    /// The rows of the level.
    pub board: Res<'w, Board>,
    /// The selection.
    pub desk: Res<'w, Desk>,
    /// The level shown.
    pub level: Res<'w, Level>,
    /// The pins.
    pub places: Res<'w, Places>,
    /// The markers, the render anchor and the player.
    pub marks: here::Source<'w, 's>,
    /// The universe.
    pub universe: Option<Res<'w, Universe>>,
    /// The course and how its route goes.
    pub course: (Res<'w, Destination>, Res<'w, RouteStatus>),
    /// Where the player sits and how fast the ship flies.
    pub seat: (Option<Res<'w, Location>>, Option<Res<'w, ShipTelemetry>>),
    /// The bindings and the names of the keys.
    pub keys: (Option<Res<'w, Persistent<Settings>>>, Labels<'w>),
    /// The session, in multiplayer.
    pub session: Option<Res<'w, Link>>,
    /// Where the letters typed go.
    pub typing: Res<'w, Typing>,
}

impl Source<'_, '_> {
    /// Returns the markers of the other players, in the order of their rows.
    pub fn friends(&self) -> impl Iterator<Item = &Marker> {
        let all = self.marks.0.0.iter();
        all.filter(|marker| marker.kind == MarkerKind::Friend)
    }

    /// Returns the world whose surface is shown, on a surface.
    pub fn body(&self) -> Option<BodyId> {
        match *self.level {
            Level::Planet(body) => Some(body),
            Level::Chart => None,
        }
    }

    /// Returns what the list is made from.
    pub fn counts(&self) -> Counts {
        Counts {
            rows: self.body().is_none().then_some(self.board.lines.len()),
            pins: self.places.pins.len(),
            friends: self.friends().count(),
            session: self.session.is_some(),
        }
    }

    /// Returns the selected pin and its index.
    pub fn pin(&self) -> Option<(usize, &Pin)> {
        let index = self.places.selected?;
        Some((index, self.places.pins.get(index)?))
    }

    /// Returns the row the panel describes, with its record when that is known: the row under
    /// the cursor on a chart, and on a surface the row of the world shown.
    pub fn line(&self) -> Option<(&Line, Option<&PlanetSpec>)> {
        let lines = &self.board.lines;
        let index = match self.body() {
            Some(body) => lines
                .iter()
                .position(|line| line.target == Target::Body(body))?,
            None => self.board.cursor,
        };
        let world = self.board.worlds.get(index).and_then(Option::as_ref);
        Some((lines.get(index)?, world))
    }

    /// Returns the kind of thing selected.
    pub fn kind(&self) -> Kind {
        let row = self.line().map(|(line, _)| line.target);
        let (pinned, surface) = (self.pin().is_some(), self.body().is_some());
        kind(self.desk.pick, pinned, surface, row)
    }

    /// Returns the place Go flies to for the thing selected: the row, the world shown, or the
    /// planet of the selected pin.
    pub fn target(&self) -> Option<Target> {
        match self.kind() {
            Kind::Pin => self.pin().map(|(_, pin)| Target::Body(pin.body)),
            Kind::World => self.body().map(Target::Body),
            Kind::Body | Kind::Star | Kind::Galaxy => self.line().map(|(line, _)| line.target),
            Kind::Mark | Kind::Friend | Kind::Nothing => None,
        }
    }
}
