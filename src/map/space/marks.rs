//! The markers of the 3D view: the ship where the chart has it, then home, the players, the
//! pins and the end of the course, each an icon at its place in the universe as the one
//! resolver of the markers gives it.

use bevy::prelude::*;

use super::draw::hide;
use super::layer::Mark;
use super::orbit::Orbit;
use super::tune::EDGE;
use crate::computer::{Board, spot};
use crate::map::pins::GLYPH_SIZE;
use crate::map::pins_draw::dress;
use crate::menus::{Marker, MarkerKind, Markers, Resolver};
use crate::space::{Anchor, Clock, UniPos};
use crate::ui::{Icon, theme};
use crate::universe::Universe;

/// The kinds of markers the view draws. The ship has its own mark, from the chart.
pub const KINDS: [MarkerKind; 4] = [
    MarkerKind::Home,
    MarkerKind::Friend,
    MarkerKind::Waypoint,
    MarkerKind::Course,
];

/// The universe, its time and the render anchor, which place a marker.
type World<'w> = Option<(Res<'w, Universe>, Res<'w, Clock>, Res<'w, Anchor>)>;

/// Returns the icon, the colour and the place of the mark at `index`: the ship at 0, then the
/// markers of [`KINDS`] in their order, each where `places` puts it in the universe.
pub fn mark(
    index: usize,
    ship: UniPos,
    markers: &[Marker],
    places: Option<&Resolver>,
) -> Option<(Icon, Color, UniPos)> {
    if index == 0 {
        return Some((Icon::ShipParked, theme::TEXT, ship));
    }
    let mut drawn = markers.iter().filter(|marker| KINDS.contains(&marker.kind));
    let marker = drawn.nth(index - 1)?;
    let look = dress(Some(marker));
    Some((look.icon, look.fill, places?.in_universe(marker.place)?))
}

/// What the markers are drawn from: the camera, the rows and the markers.
type Seen<'w> = (Res<'w, Orbit>, Res<'w, Board>, Res<'w, Markers>);

/// Places the icon of every marker in view and hides the others, when the camera, the rows or
/// the markers changed.
pub(super) fn marks(
    (orbit, board, markers): Seen,
    world: World,
    mut slots: Query<(&Mark, &mut Node, &mut Text, &mut TextColor)>,
) {
    if !(orbit.is_changed() || board.is_changed() || markers.is_changed()) {
        return;
    }
    let places = world.as_ref().map(|(universe, clock, anchor)| Resolver {
        frame: Some(anchor.frame),
        planet: None,
        sky: Some((&**universe, clock.seconds)),
    });
    for (Mark(index), mut node, mut text, mut color) in &mut slots {
        let found = mark(*index, board.ship, &markers.0, places.as_ref());
        let seen = found.and_then(|(icon, fill, at)| Some((icon, fill, orbit.eye.project(at)?.0)));
        let Some((icon, fill, point)) = seen.filter(|(.., at)| at.abs().max_element() < EDGE)
        else {
            hide(&mut node);
            continue;
        };
        let half = Vec2::splat(-0.5 * GLYPH_SIZE);
        node.set_if_neq(spot(point, half, Vec2::splat(GLYPH_SIZE)));
        let glyph = icon.glyph();
        if text.0 != glyph {
            text.0 = glyph;
        }
        color.set_if_neq(TextColor(fill));
    }
}
