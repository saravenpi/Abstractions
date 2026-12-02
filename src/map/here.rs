//! The Here group of the list of the side panel: the player, home and the ship, each a row with
//! its icon, its name and how far it is. A click on a row shows it on the flat map of its
//! planet. Every place comes from the one resolver of the markers.

use bevy::math::DVec3;
use bevy::prelude::*;
use bevy::ui_widgets::Activate;

use super::geo::coords;
use super::known::Known;
use super::level::Level;
use super::me::Me;
use super::surface::Surface;
use crate::computer::{LIST_ROW, heading, heading_row, row_node};
use crate::menus::{MarkerKind, Markers, Resolver};
use crate::space::Anchor;
use crate::ui::units::distance_short;
use crate::ui::{Icon, Role, Tip, Tone, column, frame, label, picture, theme};
use crate::universe::{BodyId, Universe};

/// What the line of the player says away from any planet.
pub const IN_SPACE: &str = "In space";

/// What the line of home or the ship says while the game gives it no place.
pub const NOWHERE: &str = "Not placed";

/// One row of the Here group.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub enum Here {
    /// The player.
    You,
    /// The home base.
    Home,
    /// The ship of the player.
    Ship,
}

/// The text at the right end of a row of the Here group.
#[derive(Component, Debug, Clone, Copy)]
pub struct HereFar(pub Here);

impl Here {
    /// Returns the icon and the name of the row.
    fn face(self) -> (Icon, &'static str) {
        match self {
            Here::You => (Icon::User, "You"),
            Here::Home => (Icon::Home, "Home"),
            Here::Ship => (Icon::ShipParked, "Ship"),
        }
    }

    /// Returns the kind of the marker the row stands for, or nothing for the player.
    fn kind(self) -> Option<MarkerKind> {
        match self {
            Here::You => None,
            Here::Home => Some(MarkerKind::Home),
            Here::Ship => Some(MarkerKind::Ship),
        }
    }
}

/// One row of the group: its icon, its name and, at the right end, how far it is.
fn row(here: Here) -> impl Bundle {
    let (icon, name) = here.face();
    let grow = Node {
        flex_grow: 1.0,
        min_width: px(0),
        overflow: Overflow::clip(),
        ..default()
    };
    (
        (here, frame(), Tip("Show on the map")),
        row_node(LIST_ROW),
        children![
            picture(icon, theme::TEXT, theme::ICON_SMALL),
            (grow, children![label(name, Role::Small, Tone::Plain)]),
            (HereFar(here), label("", Role::Small, Tone::Muted)),
        ],
    )
}

/// The Here group: its heading over the rows of the player, home and the ship.
pub fn here() -> impl Bundle {
    (
        column(percent(100), 0.0),
        children![
            (heading_row(), children![heading(Icon::User, "Here")]),
            row(Here::You),
            row(Here::Home),
            row(Here::Ship),
        ],
    )
}

/// What the rows are placed from: the markers, the render anchor and the player.
type Source<'w, 's> = (Res<'w, Markers>, Option<Res<'w, Anchor>>, Me<'w, 's>);

/// Returns the planet `here` is on and its point there, in metres from the centre: the player
/// where they stand, home and the ship where the resolver puts their marker.
fn place(here: Here, (markers, anchor, me): &Source) -> Option<(BodyId, DVec3)> {
    let Some(kind) = here.kind() else {
        return me.over();
    };
    let marker = markers.0.iter().find(|marker| marker.kind == kind)?;
    let frame = anchor.as_deref().map(|anchor| anchor.frame);
    Resolver::on(frame).on_ground(marker.place)
}

/// Returns what the right end of a row says: the latitude and longitude of the player, and for
/// home and the ship how far they are on the planet of the player, or the planet they are on,
/// as `name` names it.
pub fn said(
    here: Here,
    found: Option<(BodyId, DVec3)>,
    me: Option<(BodyId, DVec3)>,
    name: impl FnOnce(BodyId) -> String,
) -> String {
    match (here, found, me) {
        (Here::You, Some((_, at)), _) => coords(at),
        (Here::You, None, _) => IN_SPACE.to_string(),
        (_, Some((body, at)), Some((mine, feet))) if body == mine => {
            distance_short((at - feet).length())
        }
        (_, Some((body, _)), _) => name(body),
        (_, None, _) => NOWHERE.to_string(),
    }
}

/// Writes how far the player, home and the ship are, each planet named through `known`.
pub(super) fn write(
    source: Source,
    universe: Option<Res<Universe>>,
    mut texts: Query<(&HereFar, &mut Text)>,
    mut known: Local<Known>,
) {
    let Some(universe) = universe else {
        return;
    };
    known.keep(&universe);
    let me = source.2.over();
    for (HereFar(here), mut text) in &mut texts {
        let name = |body| known.of(&universe, body).0.to_string();
        let words = said(*here, place(*here, &source), me, name);
        if text.0 != words {
            text.0 = words;
        }
    }
}

/// Shows the row clicked on the flat map of its planet, looking at it.
pub(super) fn on_activate(
    event: On<Activate>,
    rows: Query<&Here>,
    source: Source,
    (mut level, mut surface): (ResMut<Level>, ResMut<Surface>),
) {
    let Ok(here) = rows.get(event.entity) else {
        return;
    };
    if let Some((body, at)) = place(*here, &source) {
        surface.focus = Some(at);
        *level = Level::Planet(body);
    }
}

#[cfg(test)]
#[path = "here_tests.rs"]
mod tests;
