//! What the buttons and the keys of the map screen change: the selection, the level shown,
//! the pins and the course. Every button and every key ends in [`Doer`], so the pointer and
//! the keyboard always do the same thing.

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;

use super::desk::Pick;
use super::entries::{Counts, Entry, chosen, entries, step};
use super::offers::{Act, Kind, kind};
use crate::computer::{Go, Target, Typing};
use crate::map::here;
use crate::map::level::Level;
use crate::map::nav::Nav;
use crate::map::places::Places;
use crate::menus::MarkerKind;
use crate::net::{Link, SessionNotice};

/// What the buttons and the keys change.
#[derive(SystemParam)]
pub struct Doer<'w, 's> {
    /// The level shown, its rows, the flat map and the selection.
    pub nav: Nav<'w>,
    /// The pins.
    pub places: ResMut<'w, Places>,
    /// Where the letters typed go.
    pub typing: ResMut<'w, Typing>,
    /// The markers, the render anchor and the player.
    pub marks: here::Source<'w, 's>,
    /// Starting a course and closing the map.
    pub go: Go<'w, 's>,
    /// The banner that says what happened to a pin.
    pub notices: MessageWriter<'w, SessionNotice>,
    /// The session, in multiplayer.
    session: Option<Res<'w, Link>>,
}

impl Doer<'_, '_> {
    /// Returns what the list is made from.
    fn counts(&self) -> Counts {
        let friend = |kind: MarkerKind| kind == MarkerKind::Friend;
        let surface = matches!(*self.nav.level, Level::Planet(_));
        Counts {
            rows: (!surface).then_some(self.nav.board.lines.len()),
            pins: self.places.pins.len(),
            friends: self.marks.0.0.iter().filter(|m| friend(m.kind)).count(),
            session: self.session.is_some(),
        }
    }

    /// Returns the place under the cursor of the chart.
    fn row(&self) -> Option<Target> {
        let board = &self.nav.board;
        board.lines.get(board.cursor).map(|line| line.target)
    }

    /// Returns the kind of thing selected.
    pub fn kind(&self) -> Kind {
        let pinned = self.places.selected.is_some();
        let surface = matches!(*self.nav.level, Level::Planet(_));
        kind(self.nav.desk.pick, pinned, surface, self.row())
    }

    /// Returns the place Go flies to for a row or for the world shown.
    pub fn target(&self) -> Option<Target> {
        match (self.kind(), *self.nav.level) {
            (Kind::World, Level::Planet(body)) => Some(Target::Body(body)),
            (Kind::Body | Kind::Star | Kind::Galaxy, _) => self.row(),
            _ => None,
        }
    }

    /// Selects `entry` of the list: one thing is selected at a time, so a pin lets go of the
    /// row and a row of the pin.
    pub fn select(&mut self, entry: Entry) {
        let (pin, pick) = match entry {
            Entry::Row(_) => (None, Pick::Row),
            Entry::Pin(index) => (Some(index), Pick::Pin),
            Entry::Mark(mark) => (None, Pick::Mark(mark)),
            Entry::Friend(index) => (None, Pick::Friend(index)),
            Entry::Head(_) | Entry::Empty(_) => return,
        };
        if let Entry::Row(index) = entry {
            let by = index as isize - self.nav.board.cursor as isize;
            self.nav.board.step(by);
        }
        if self.places.selected != pin {
            self.places.selected = pin;
        }
        self.nav.desk.pick = pick;
    }

    /// Moves the selection `by` entries down the list.
    pub fn step(&mut self, by: isize) {
        let list = entries(self.counts());
        let board = &self.nav.board;
        let now = chosen(self.nav.desk.pick, board.cursor, self.places.selected);
        if let Some(entry) = step(&list, now, by) {
            self.select(entry);
        }
    }

    /// Lets go of a selection that no longer stands: a pin once none is selected, and a row
    /// on a surface, which lists none. A pin selected on the map becomes the selection.
    pub fn settle(&mut self) {
        let surface = matches!(*self.nav.level, Level::Planet(_));
        let rest = [Pick::Row, Pick::None][usize::from(surface)];
        let wanted = match (self.places.selected, self.nav.desk.pick) {
            (Some(_), _) => Pick::Pin,
            (None, Pick::Pin) => rest,
            (None, Pick::Row) if surface => Pick::None,
            (None, pick) => pick,
        };
        if self.nav.desk.pick != wanted {
            self.nav.desk.pick = wanted;
        }
    }

    /// Does `act`.
    pub fn run(&mut self, act: Act) {
        match act {
            Act::Open => self.open(),
            Act::Go => self.fly(),
            Act::Home => self.go.home(),
            Act::Pin => self.drop_pin(),
            Act::Rename => self.rename(),
            Act::Remove => self.remove(),
            Act::Back => {
                self.nav.back();
            }
        }
    }
}
