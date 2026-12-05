//! Moving between the levels: showing a level, going into a place, and going back to the
//! level before.

use bevy::ecs::system::SystemParam;
use bevy::math::DVec3;
use bevy::prelude::*;

use super::Place;
use crate::computer::{Board, Tab, Target};
use crate::map::geo::{copy_near, to_chart};
use crate::map::level::Level;
use crate::map::roam::focused;
use crate::map::screen::{Desk, Pick, Scope, levels};
use crate::map::surface::Surface;
use crate::space::Location;
use crate::universe::BodyId;

/// What showing a level changes.
#[derive(SystemParam)]
pub struct Nav<'w> {
    /// The level shown.
    pub level: ResMut<'w, Level>,
    /// The rows of the level and what they chart.
    pub board: ResMut<'w, Board>,
    /// The flat map of a planet.
    pub surface: ResMut<'w, Surface>,
    /// The selection and the way back.
    pub desk: ResMut<'w, Desk>,
    /// How the diagram is looked at.
    pub scope: ResMut<'w, Scope>,
    /// Where the player is, whose star a chart with nothing inside shows.
    location: Option<Res<'w, Location>>,
}

impl Nav<'_> {
    /// Returns the level shown now.
    pub fn here(&self) -> Place {
        let ship = self.location.as_ref().map(|at| at.body.star);
        let chart = (self.board.tab, self.board.inside);
        Place::shown(*self.level, chart, ship.unwrap_or_default())
    }

    /// Returns the deepest place the player is in: the world they are on or nearest to.
    pub fn mine(&self) -> Place {
        let body = self.location.as_ref().map(|at| at.body);
        body.map_or(Place::Universe, Place::Planet)
    }

    /// Returns the place each tab shows, from the surface out.
    pub fn tabs(&self) -> [Option<Place>; levels::LEVELS] {
        levels::tabs(self.here(), self.desk.deep, self.mine())
    }

    /// Puts the rows of `tab` on `inside` on the board, with the cursor on `seek` when the
    /// rows have it. Rows already there are kept.
    fn rows(&mut self, (tab, inside): (Tab, Option<Target>), seek: Option<Target>) {
        if (self.board.tab, self.board.inside) != (tab, inside) {
            self.board.open(tab, inside);
            self.board.seek = seek;
            return;
        }
        let row = seek.and_then(|seek| self.board.lines.iter().position(|l| l.target == seek));
        if let Some(row) = row {
            let by = row as isize - self.board.cursor as isize;
            self.board.step(by);
        }
    }

    /// Shows the level of `place` whole, with the row of the place below it selected, and
    /// leaves the way back as it is. Nothing happens when it is the level shown.
    pub fn show(&mut self, place: Place) {
        if self.here() == place {
            return;
        }
        let seek = levels::seek(place, self.desk.deep, self.mine());
        let (chart, level) = match place {
            Place::Planet(body) => (
                (Tab::System, Some(Target::Star(body.star))),
                Level::Planet(body),
            ),
            Place::System(star) => ((Tab::System, Some(Target::Star(star))), Level::Chart),
            Place::Galaxy(galaxy) => ((Tab::Galaxy, Some(Target::Galaxy(galaxy))), Level::Chart),
            Place::Universe => ((Tab::Universe, None), Level::Chart),
        };
        self.rows(chart, seek.or(levels::target(place)));
        *self.level = level;
        self.desk.turned(place);
        self.scope.reset();
        self.desk.pick = [Pick::Row, Pick::None][usize::from(level != Level::Chart)];
    }

    /// Goes into `place` and remembers the level left, so Back returns to it.
    pub fn enter(&mut self, place: Place) {
        let from = self.here();
        if from != place {
            self.desk.trail.push(from);
            self.show(place);
        }
    }

    /// Goes back to the level before, or up one level when there is none. Returns false at
    /// the galaxies with no level before, where there is nowhere to go back to.
    pub fn back(&mut self) -> bool {
        let before = self.desk.trail.pop().or_else(|| self.here().parent());
        if let Some(place) = before {
            self.show(place);
        }
        before.is_some()
    }

    /// Looks at the point `at` of `body`, in metres from its centre: on the flat map of that
    /// body, which opens when another level is shown.
    pub fn look(&mut self, body: BodyId, at: DVec3) {
        if self.here() != Place::Planet(body) {
            self.surface.focus = Some(at);
            self.enter(Place::Planet(body));
            return;
        }
        let x = self.surface.goal.centre.x;
        let zoom = self.surface.goal.zoom;
        self.surface.goal = focused(copy_near(to_chart(at), x), zoom);
    }
}
