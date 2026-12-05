//! The three marks every level of the map lists: the player, home and the ship, each with its
//! icon, its name and how far it is. Every place comes from the one resolver of the markers.

use bevy::math::DVec3;
use bevy::prelude::*;

use super::geo::coords;
use super::me::Me;
use crate::menus::{MarkerKind, Markers, Resolver};
use crate::space::Anchor;
use crate::ui::Icon;
use crate::ui::units::distance_short;
use crate::universe::BodyId;

/// What the line of the player says away from any planet.
pub const IN_SPACE: &str = "In space";

/// What the line of home or the ship says while the game gives it no place.
pub const NOWHERE: &str = "Not placed";

/// One of the three marks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Here {
    /// The player.
    You,
    /// The home base.
    Home,
    /// The ship of the player.
    Ship,
}

impl Here {
    /// Returns the icon and the name of the row.
    pub fn face(self) -> (Icon, &'static str) {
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

/// What the rows are placed from: the markers, the render anchor and the player.
pub type Source<'w, 's> = (Res<'w, Markers>, Option<Res<'w, Anchor>>, Me<'w, 's>);

/// Returns the planet `here` is on and its point there, in metres from the centre: the player
/// where they stand, home and the ship where the resolver puts their marker.
pub fn place(here: Here, (markers, anchor, me): &Source) -> Option<(BodyId, DVec3)> {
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

#[cfg(test)]
#[path = "here_tests.rs"]
mod tests;
