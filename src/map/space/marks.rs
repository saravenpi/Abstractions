//! The markers of the 3D view: the ship where the chart has it, then home, the players, the
//! pins and the end of the course, each an icon at its place in the universe as the one
//! resolver of the markers gives it, with its name beside it.

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;

use super::draw::{hide, to_map};
use super::layer::{Mark, MarkIcon, MarkName};
use super::orbit::Orbit;
use super::tune::{EDGE, MARKS};
use crate::computer::{Board, REACH, spot};
use crate::map::pins_draw::{Dress, dress};
use crate::menus::{Marker, MarkerKind, Markers, Resolver};
use crate::space::{Anchor, Clock, UniPos};
use crate::ui::{Icon, theme};
use crate::universe::Universe;
use crate::world::Planet;

/// The kinds of markers the view draws. The ship has its own mark, from the chart.
pub const KINDS: [MarkerKind; 5] = [
    MarkerKind::Home,
    MarkerKind::Friend,
    MarkerKind::Waypoint,
    MarkerKind::Favourite,
    MarkerKind::Course,
];

/// The look of the mark of the ship.
const SHIP: Dress<'static> = Dress {
    icon: Icon::ShipParked,
    fill: theme::TEXT,
    name: "Ship",
};

/// One mark drawn: its node in the pool, the marker it stands for by its place in [`Markers`]
/// or nothing for the ship, and its chart point.
pub type Drawn = (usize, Option<usize>, Vec2);

/// The marks drawn this frame, which the pointer picks from, and the one under the pointer by
/// its place in that list.
#[derive(Resource, Debug, Clone, Default, PartialEq)]
pub struct Marked {
    /// The marks drawn, in the order of the pool.
    pub spots: Vec<Drawn>,
    /// The mark under the pointer.
    pub hover: Option<usize>,
}

impl Marked {
    /// Returns the mark nearest to the pointer at `at`, in map units, within the reach of the
    /// pointer.
    pub fn near(&self, at: Vec2) -> Option<usize> {
        let away = |index: usize| to_map(self.spots[index].2).distance(at);
        let held = (0..self.spots.len()).filter(|index| away(*index) <= REACH);
        held.min_by(|a, b| away(*a).total_cmp(&away(*b)))
    }

    /// Returns the marker of the mark under the pointer, or nothing over the ship or no mark.
    pub fn pointed(&self) -> Option<usize> {
        self.spots.get(self.hover?)?.1
    }
}

/// Returns the marker, the look and the place of the mark at `index`: the ship at 0, then the
/// markers of [`KINDS`] in their order, each where `places` puts it in the universe.
pub fn mark<'a>(
    index: usize,
    ship: UniPos,
    markers: &'a [Marker],
    places: Option<&Resolver>,
) -> Option<(Option<usize>, Dress<'a>, UniPos)> {
    if index == 0 {
        return Some((None, SHIP, ship));
    }
    let mut drawn = markers
        .iter()
        .enumerate()
        .filter(|(_, marker)| KINDS.contains(&marker.kind));
    let (at, marker) = drawn.nth(index - 1)?;
    let place = places?.in_universe(marker.place)?;
    Some((Some(at), dress(Some(marker)), place))
}

/// What one node of the pool shows this frame, kept between frames so its name is not
/// allocated again.
#[derive(Debug, Clone, Default)]
pub struct Face {
    /// The icon, or nothing while the node is hidden.
    icon: Option<Icon>,
    /// The colour of the icon.
    fill: Color,
    /// The name written beside the icon.
    name: String,
}

impl Face {
    /// Shows `look`: its icon in its colour and its name.
    fn wear(&mut self, look: &Dress) {
        (self.icon, self.fill) = (Some(look.icon), look.fill);
        self.name.clear();
        self.name.push_str(look.name);
    }
}

/// The nodes of the pool: each mark, its icon and its name.
#[derive(SystemParam)]
pub struct Pool<'w, 's> {
    /// The nodes moved to the marks.
    slots: Query<'w, 's, (&'static Mark, &'static mut Node)>,
    /// Their icons.
    icons: Query<
        'w,
        's,
        (&'static MarkIcon, &'static mut Text, &'static mut TextColor),
        Without<MarkName>,
    >,
    /// Their names.
    names: Query<
        'w,
        's,
        (&'static MarkName, &'static mut Text, &'static mut TextColor),
        Without<MarkIcon>,
    >,
}

/// Writes the icons and the names of the pool as `faces` says, the name of the node `lit` in
/// the text colour and the others quieter.
fn paint(pool: &mut Pool, faces: &[Face], lit: Option<usize>) {
    for (MarkIcon(index), mut text, mut color) in &mut pool.icons {
        let Some((icon, fill)) = faces
            .get(*index)
            .and_then(|face| Some((face.icon?, face.fill)))
        else {
            continue;
        };
        let glyph = icon.glyph();
        if text.0 != glyph {
            text.0 = glyph;
        }
        color.set_if_neq(TextColor(fill));
    }
    for (MarkName(index), mut text, mut color) in &mut pool.names {
        let Some(face) = faces.get(*index) else {
            continue;
        };
        if text.0 != face.name {
            text.0.clone_from(&face.name);
        }
        let tint = [theme::TEXT_2, theme::TEXT][usize::from(lit == Some(*index))];
        color.set_if_neq(TextColor(tint));
    }
}

/// The universe, its time, the render anchor and the streamed planet, which place a marker.
type World<'w> = (
    Option<(Res<'w, Universe>, Res<'w, Clock>, Res<'w, Anchor>)>,
    Option<Res<'w, Planet>>,
);

/// Returns the resolver of the markers for the universe at its time, seen from the render
/// anchor, with the streamed planet.
fn resolver<'a>(
    (universe, clock, anchor): (&'a Universe, &Clock, &Anchor),
    planet: Option<&'a Planet>,
) -> Resolver<'a> {
    Resolver {
        frame: Some(anchor.frame),
        planet,
        sky: Some((universe, clock.seconds)),
    }
}

/// Returns the chart point the view draws the place `at` at, or nothing when it lies outside
/// the system or the galaxy shown, behind the camera or far past the edge of the map. Far
/// beyond the place shown, a marker would be drawn where the perspective puts it, on what the
/// view shows, though it is not there.
fn sight(orbit: &Orbit, at: UniPos, universe: Option<&Universe>) -> Option<Vec2> {
    let shown = universe.zip(orbit.shown);
    let held = shown.is_none_or(|(universe, place)| place.holds(at, universe));
    let point = orbit.eye.project(at).filter(|_| held)?.0;
    (point.abs().max_element() < EDGE).then_some(point)
}

/// What the markers are drawn from: the camera, the rows and the markers.
type Seen<'w> = (Res<'w, Orbit>, Res<'w, Board>, Res<'w, Markers>);

/// Places the icon and the name of every marker in view and hides the others, when the
/// camera, the rows, the markers or the mark under the pointer changed, and keeps the marks
/// drawn for the pointer. A marker outside the system or the galaxy shown is not drawn.
pub(super) fn marks(
    (orbit, board, markers): Seen,
    (world, planet): World,
    mut marked: ResMut<Marked>,
    mut pool: Pool,
    mut kept: Local<(Vec<Face>, Vec<Drawn>)>,
) {
    if !(orbit.is_changed() || board.is_changed() || markers.is_changed() || marked.is_changed()) {
        return;
    }
    let sky = world
        .as_ref()
        .map(|(universe, clock, anchor)| (&**universe, &**clock, &**anchor));
    let places = sky.map(|sky| resolver(sky, planet.as_deref()));
    let universe = sky.map(|(universe, ..)| universe);
    let (faces, drawn) = &mut *kept;
    faces.resize_with(MARKS, Face::default);
    drawn.clear();
    for (Mark(index), mut node) in &mut pool.slots {
        let found = mark(*index, board.ship, &markers.0, places.as_ref());
        let seen =
            found.and_then(|(marker, look, at)| Some((marker, look, sight(&orbit, at, universe)?)));
        let face = &mut faces[*index];
        let Some((marker, look, point)) = seen else {
            face.icon = None;
            hide(&mut node);
            continue;
        };
        node.set_if_neq(spot(point, Vec2::ZERO, Vec2::ZERO));
        face.wear(&look);
        drawn.push((*index, marker, point));
    }
    let lit = marked.hover.and_then(|at| Some(marked.spots.get(at)?.0));
    paint(&mut pool, faces, lit);
    if marked.spots != *drawn {
        marked.spots.clone_from(drawn);
    }
}

#[cfg(test)]
#[path = "marks_tests.rs"]
mod tests;
