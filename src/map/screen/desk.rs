//! What the map screen keeps between frames: the one thing selected and the levels to go back
//! to in [`Desk`], and how the square map is looked at in [`Scope`].

use bevy::prelude::*;

use super::diagram::lanes::Lane;
use super::levels;
use crate::computer::Lens;
use crate::map::here::Here;
use crate::map::nav::Place;

/// The one thing selected on the map screen. The detail panel shows it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Pick {
    /// Nothing: on a surface, the panel shows the world itself.
    #[default]
    None,
    /// The row of the level under the cursor of the board: a body, a star or a galaxy.
    Row,
    /// The selected pin of the pins.
    Pin,
    /// The player, home or the ship.
    Mark(Here),
    /// The player at this rank among the friends.
    Friend(usize),
    /// A belt or a comet of the system chart, by its index among the lanes.
    Lane(usize),
}

impl Pick {
    /// Returns the index of the belt or comet picked, when the pick is one.
    pub fn lane(self) -> Option<usize> {
        match self {
            Pick::Lane(index) => Some(index),
            _ => None,
        }
    }
}

/// The selection of the map screen and the levels to go back to.
#[derive(Resource, Debug, Clone, Default)]
pub struct Desk {
    /// The one thing selected.
    pub pick: Pick,
    /// The row under the pointer, on the diagram or in the list.
    pub hover: Option<usize>,
    /// The belt or the comet under the pointer on the chart, when no row is under it.
    pub lane: Option<usize>,
    /// The levels left on the way in, the last one first to go back to.
    pub trail: Vec<Place>,
    /// The deepest place looked at, which the tabs under the level shown lead back to.
    pub deep: Option<Place>,
}

impl Desk {
    /// Returns true while Back has a level to return to, so Escape does not close the map.
    pub fn can_go_back(&self) -> bool {
        !self.trail.is_empty()
    }

    /// Notes that the map now shows `place`: nothing is under the pointer any more.
    pub fn turned(&mut self, place: Place) {
        self.deep = levels::deepest(self.deep, place);
        self.hover = None;
        self.lane = None;
    }
}

/// How the square map is looked at and where the pointer is on it.
#[derive(Resource, Debug, Clone, Default)]
pub struct Scope {
    /// How the diagram is looked at.
    pub lens: Lens,
    /// The lens the diagram glides to after a click focused a body, until it is there or a
    /// hand moves the diagram.
    pub goal: Option<Lens>,
    /// Where each row is drawn on the diagram, from -1 to 1 on both axes with north up.
    pub spots: Vec<Vec2>,
    /// The belts and comets of the system chart, which the pointer picks.
    pub lanes: Vec<Lane>,
    /// How wide the disc of each row is drawn, in pixels.
    pub widths: Vec<f32>,
    /// The colour of the disc of each row, or nothing for one whose record is not known.
    pub paints: Vec<Option<Color>>,
    /// True while the pointer is over the panel of the map.
    pub over: bool,
    /// Where the pointer is on the map, in pixels from its top left corner.
    pub at: Vec2,
    /// The side of the square chart scale in pixels, or zero before it is laid out.
    pub side: f32,
    /// The full inner rectangular size of a chart container in pixels, or zero before layout.
    pub chart: Vec2,
    /// The size in pixels of the flat map of a planet, which covers the whole panel of the map,
    /// or zero before it is laid out.
    pub view: Vec2,
    /// Where the left button went down on the map, while it is held.
    pub held: Option<Vec2>,
    /// True once the held pointer moved far enough to drag the map.
    pub dragged: bool,
}

impl Scope {
    /// Returns the inner chart container size in pixels, falling back to a square of `side`.
    pub fn chart(&self) -> Vec2 {
        match self.chart.cmpgt(Vec2::ZERO).all() {
            true => self.chart,
            false => Vec2::splat(self.side),
        }
    }

    /// Returns how many times wider than high the flat map of a planet is, or 1 before it is
    /// laid out.
    pub fn wide(&self) -> f32 {
        match self.view.y > 0.0 {
            true => self.view.x / self.view.y,
            false => 1.0,
        }
    }

    /// Shows the diagram whole again with nothing held, as the level changes.
    pub fn reset(&mut self) {
        self.lens = Lens::default();
        self.goal = None;
        self.spots.clear();
        self.lanes.clear();
        self.widths.clear();
        self.paints.clear();
        (self.held, self.dragged) = (None, false);
    }
}
