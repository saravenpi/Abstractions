//! Moving between the levels: showing a level, going into a place once the map eased onto it,
//! and going up one level.

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;

use super::{DIVE_TIME, Place, Stop, Trail};
use crate::computer::{Board, Lens, MapView, Tab, Target};
use crate::map::level::Level;
use crate::map::surface::Surface;
use crate::space::Location;

/// What showing a level changes.
#[derive(SystemParam)]
pub struct Nav<'w> {
    /// The level shown.
    level: ResMut<'w, Level>,
    /// The tab of the chart and what it charts.
    board: ResMut<'w, Board>,
    /// The chart.
    view: ResMut<'w, MapView>,
    /// The flat map of a planet.
    surface: ResMut<'w, Surface>,
    /// The place the map eases onto before it goes into it.
    trail: ResMut<'w, Trail>,
    /// Where the player is, whose star a chart with nothing inside shows.
    location: Option<Res<'w, Location>>,
}

impl Nav<'_> {
    /// Returns the level shown now.
    pub fn here(&self) -> Place {
        let ship = self
            .location
            .as_ref()
            .map(|at| at.body.star)
            .unwrap_or_default();
        let chart = (self.board.tab, self.board.inside);
        Place::shown(*self.level, chart, ship)
    }

    /// Shows the chart of `tab` on `inside` whole, with nothing pointed at or picked.
    fn chart(&mut self, (tab, inside): (Tab, Option<Target>), same: bool) {
        if *self.level != Level::Chart {
            *self.level = Level::Chart;
        }
        if !same {
            self.board.open(tab, inside);
        }
        let (view, lens) = (&mut *self.view, Lens::default());
        (view.tab, view.lens, view.goal, view.cursor) = (tab, lens, lens, 0);
        (view.hover, view.clicked, view.into) = (None, None, None);
        (view.picked, view.marked) = (false, false);
    }

    /// Shows the level of `stop`. A planet opens as its lens says, or as it opens; a chart
    /// opens whole. Coming out of a planet keeps it, so the 3D view of its system frames it.
    pub fn go(&mut self, stop: Stop) {
        let same = self.here() == stop.place;
        let left = match *self.level {
            Level::Planet(body) if !same => Some(body),
            _ => None,
        };
        self.surface.left = left;
        match stop.place {
            Place::Planet(_) if same => self.surface.goal = stop.lens.unwrap_or(self.surface.goal),
            Place::Planet(body) => {
                self.surface.again = stop.lens;
                *self.level = Level::Planet(body);
            }
            Place::Universe => self.chart((Tab::Universe, None), same),
            Place::Galaxy(galaxy) => self.chart((Tab::Galaxy, Some(Target::Galaxy(galaxy))), same),
            Place::System(star) => self.chart((Tab::System, Some(Target::Star(star))), same),
        }
    }

    /// Goes into `place`, as it opens. Nothing happens when it is the level shown.
    pub fn enter(&mut self, place: Place) {
        if self.here() != place {
            self.go(Stop { place, lens: None });
        }
    }

    /// Goes up one level, to the level around the one shown, as the path over the map reads.
    /// Nothing happens at the universe.
    pub fn up(&mut self) {
        if let Some(place) = self.here().parent() {
            self.trail.pending = None;
            self.go(Stop { place, lens: None });
        }
    }
}

/// Takes a place the map was asked to go into, then goes into it once the chart has eased
/// onto it or [`DIVE_TIME`] has passed. A place that is the level shown is only eased onto.
pub(super) fn descend(time: Res<Time>, mut nav: Nav) {
    if let Some(target) = nav.view.into.take() {
        let place = Place::of(target);
        if place != nav.here() {
            nav.trail.pending = Some((place, DIVE_TIME));
        }
    }
    let Some((place, left)) = nav.trail.pending else {
        return;
    };
    let left = left - time.delta_secs();
    let eased = nav.view.lens == nav.view.goal;
    nav.trail.pending = (left > 0.0 && !eased).then_some((place, left));
    if nav.trail.pending.is_none() {
        nav.enter(place);
    }
}
