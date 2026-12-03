//! The markers on the map: the player, the friends in their colours, the pins, home and the
//! ship, each drawn as its icon with its name, over nothing: no square sits behind a marker.
//!
//! A fixed pool of nodes is spawned with the map and moved every frame, so a moving friend
//! costs no spawn. On a planet every marker on it is drawn; on a chart the friends and the
//! waypoints, on the mark of the body they are on.

use bevy::ecs::system::SystemParam;
use bevy::math::DVec2;
use bevy::prelude::*;

use super::geo::to_chart;
use super::level::Level;
use super::me::Me;
use super::spots::place;
use crate::computer::{Board, MapView};
use crate::menus::{MarkerKind, Markers, Resolver};
use crate::space::{Anchor, Clock};
use crate::ui::{Icon, Role, picture, text, theme};
use crate::universe::Universe;
use crate::world::Planet;

/// Markers drawn at most at once.
pub const POOL: usize = 32;

/// One marker to draw: its chart point and the marker it stands for, or nothing for the player.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Pin {
    /// Chart point of the marker on the level shown, in f64 so that a flat map zoomed close
    /// draws it on its pixel.
    pub at: DVec2,
    /// Index of the marker in [`Markers`], or nothing for the player.
    pub marker: Option<usize>,
}

/// The markers drawn this frame, the player first when on the planet shown.
#[derive(Resource, Debug, Clone, Default, PartialEq)]
pub struct Pins(pub Vec<Pin>);

/// Marks the layer the pool is spawned in, over the planet and the chart.
#[derive(Component)]
pub struct PinLayer;

/// One node of the pool, at the point of the marker it draws.
#[derive(Component, Debug, Clone, Copy)]
pub struct PinSlot(pub usize);

/// The icon of a node of the pool.
#[derive(Component, Debug, Clone, Copy)]
pub struct PinDot(pub usize);

/// The name of a node of the pool.
#[derive(Component, Debug, Clone, Copy)]
pub struct PinLabel(pub usize);

/// Side in pixels of the footprint of a marker, which names keep clear of.
pub const DOT: f32 = 8.0;

/// Side in pixels of the icon of a marker that is not the selected one.
pub const GLYPH_SIZE: f32 = theme::ICON_SMALL;

/// Pixels from the point of a marker to the start of its name.
pub const NAME_GAP: f32 = 12.0;

/// The icon of a node of the pool, centred on its point.
fn dot(index: usize) -> impl Bundle {
    let node = Node {
        position_type: PositionType::Absolute,
        left: px(-0.5 * GLYPH_SIZE),
        top: px(-0.5 * GLYPH_SIZE),
        width: px(GLYPH_SIZE),
        height: px(GLYPH_SIZE),
        ..default()
    };
    (
        PinDot(index),
        node,
        picture(Icon::MapPin, theme::PIN, GLYPH_SIZE),
    )
}

/// The name of a node of the pool, to the right of its icon.
fn name(index: usize) -> impl Bundle {
    let node = Node {
        position_type: PositionType::Absolute,
        left: px(NAME_GAP),
        top: px(-0.5 * Role::Small.line()),
        ..default()
    };
    let words = text("", Role::Small, theme::TEXT);
    (PinLabel(index), node, words, TextLayout::no_wrap())
}

/// One hidden node of the pool.
fn slot(index: usize) -> impl Bundle {
    let anchor = Node {
        display: Display::None,
        position_type: PositionType::Absolute,
        ..default()
    };
    (PinSlot(index), anchor, children![dot(index), name(index)])
}

/// The layer of the markers over the whole map, with its pool of hidden nodes.
pub fn pin_layer() -> impl Bundle {
    let node = Node {
        position_type: PositionType::Absolute,
        width: percent(100),
        height: percent(100),
        ..default()
    };
    (
        PinLayer,
        node,
        Children::spawn(SpawnIter((0..POOL).map(slot))),
    )
}

/// What the markers are placed from.
#[derive(SystemParam)]
pub struct Source<'w, 's> {
    /// The level shown.
    level: Res<'w, Level>,
    /// Every marker of this frame.
    markers: Res<'w, Markers>,
    /// Where the player is.
    me: Me<'w, 's>,
    /// The rows of the chart.
    board: Res<'w, Board>,
    /// The dots of the chart.
    view: Res<'w, MapView>,
    /// The universe, its time and the render anchor.
    world: Option<(Res<'w, Universe>, Res<'w, Clock>, Res<'w, Anchor>)>,
    /// The streamed planet, which turns a place given from orbit onto its ground.
    planet: Option<Res<'w, Planet>>,
}

impl Source<'_, '_> {
    /// Returns the resolver of the markers: the anchor, the streamed planet and the universe.
    fn places(&self) -> Resolver<'_> {
        let world = self.world.as_ref();
        Resolver {
            frame: world.map(|(_, _, anchor)| anchor.frame),
            planet: self.planet.as_deref(),
            sky: world.map(|(universe, clock, _)| (&**universe, clock.seconds)),
        }
    }

    /// Returns the chart point of the marker at `index` on the flat map of the planet shown: a
    /// marker on that planet, or given in the anchor frame while the anchor is on it or, from
    /// orbit, over it. The course is left out: it leads to another world, not to a place here.
    fn on_planet(&self, index: usize) -> Option<DVec2> {
        let Level::Planet(body) = *self.level else {
            return None;
        };
        let marker = self.markers.0.get(index)?;
        let place = (marker.kind != MarkerKind::Course).then_some(marker.place)?;
        Some(to_chart(self.places().on_body(place, body)?))
    }

    /// Returns the chart point of the marker at `index` on the chart shown: friends and
    /// the active pin only, since the chart draws home and the ship itself.
    fn on_chart(&self, index: usize) -> Option<DVec2> {
        let marker = self.markers.0.get(index)?;
        let kinds = [MarkerKind::Friend, MarkerKind::Waypoint];
        let chart = (&*self.board, self.view.dots.as_slice(), self.view.span);
        let places = self.places();
        let at = kinds
            .contains(&marker.kind)
            .then(|| place(marker, chart, &places))??;
        Some(at.as_dvec2())
    }
}

/// Finds where every marker is drawn on the level shown, the player first on its planet. The
/// list is gathered aside and written only when it changed, so the frames it stays the same
/// do not count as changes.
pub(super) fn collect(source: Source, mut pins: ResMut<Pins>, mut found: Local<Pins>) {
    let list = &mut found.0;
    list.clear();
    if let Level::Planet(body) = *source.level
        && let Some((_, at)) = source.me.over().filter(|(on, _)| *on == body)
    {
        list.push(Pin {
            at: to_chart(at),
            marker: None,
        });
    }
    let planet = matches!(*source.level, Level::Planet(_));
    for index in 0..source.markers.0.len() {
        let at = match planet {
            true => source.on_planet(index),
            false => source.on_chart(index),
        };
        if let Some(at) = at.filter(|_| list.len() < POOL) {
            list.push(Pin {
                at,
                marker: Some(index),
            });
        }
    }
    if pins.0 != found.0 {
        pins.0.clone_from(&found.0);
    }
}
