//! Drawing the diagram on its sheet: the rings, a disc for each body sized by what it is, a
//! halo around the selected one and the one under the pointer, the dotted line of the course
//! and the names. It is drawn again only when what it shows changed; panning moves the
//! sheet and draws nothing.

use bevy::prelude::*;

use super::ring::{marks, orbits, tag_size};
use super::spots::pixel;
use super::tags::{COURSE, YOU, order, route, title, you};
use super::{Sheet, system};
use crate::computer::{
    Board, Destination, Line, MOST_LABELS, Plea, Tab, Target, label_at, place, room, spot,
};
use crate::map::screen::desk::{Desk, Pick, Scope};
use crate::map::spots::row_of;
use crate::menus::{Marker, MarkerKind, Markers};
use crate::space::Clock;
use crate::ui::theme;
use crate::universe::Universe;

/// Pixels a halo reaches past the edge of its disc.
const HALO: f32 = 10.0;

/// Pixels between the edge of a disc and its name.
const NAME_GAP: f32 = 6.0;

/// The zoom from which the moons are named.
const MOON_NAMES: f32 = 2.5;

/// What the diagram was drawn from, so it is drawn again only when one of them changed.
#[derive(Debug, Clone, PartialEq)]
pub struct Key {
    /// The chart drawn.
    tab: Tab,
    /// How close the lens is and how wide the map is, which place the names.
    scale: (f32, f32),
    /// The selected row and the row under the pointer.
    marked: [Option<usize>; 2],
    /// The course.
    course: Option<Target>,
}

/// Spawns a round fill `width` pixels wide in `color`, centred on the chart point `at`.
fn disc(sheet: &mut ChildSpawnerCommands, at: Vec2, (width, color): (f32, Color)) {
    let node = Node {
        border_radius: BorderRadius::all(px(theme::RADIUS_PILL)),
        ..spot(at, Vec2::splat(-0.5 * width), Vec2::splat(width))
    };
    sheet.spawn((node, BackgroundColor(color)));
}

/// Most names drawn on a chart of far things, the nearest first: the list has them all.
const FAR_NAMES: usize = 12;

/// Pixels between the selected disc and its ring, and the thickness of that ring.
const RIM: f32 = 2.0;

/// Returns the rooms no name may cross: the square of each disc and the label of each ring of
/// distance, in pixels of the map.
fn blocked(board: &Board, scope: &Scope) -> Vec<Rect> {
    let at = |point: Vec2| pixel(scope.lens, scope.side, point);
    let square = |(index, spot): (usize, &Vec2)| {
        let width = scope.widths.get(index).copied().unwrap_or(0.0);
        Rect::from_center_size(at(*spot), Vec2::splat(width))
    };
    let tag = |(radius, words): (f32, String)| {
        Rect::from_center_size(at(Vec2::new(0.0, -radius)), tag_size(&words))
    };
    let discs = scope.spots.iter().enumerate().map(square);
    discs.chain(marks(board).into_iter().map(tag)).collect()
}

/// Returns the name each row shows: its title, then that the player is there, that the course
/// leads there, and the name of each other player and of the active pin on it. The row
/// `chosen`, the selected one, also says its class when its record is known.
fn names(
    board: &Board,
    (course, chosen): (Option<Target>, Option<usize>),
    markers: &Markers,
) -> Vec<String> {
    let me = you(&board.lines, board.here);
    let shown = [MarkerKind::Friend, MarkerKind::Waypoint];
    let class = |index: usize| {
        let known = board.worlds.get(index)?.as_ref()?;
        (chosen == Some(index)).then(|| known.record.class.label().to_string())
    };
    let name = |(index, line): (usize, &Line)| {
        let here = (me == Some(index)).then(|| YOU.to_string());
        let aimed = (course == Some(line.target)).then(|| COURSE.to_string());
        let on = |marker: &&Marker| {
            shown.contains(&marker.kind) && row_of(marker, &board.lines) == Some(index)
        };
        let others = markers
            .0
            .iter()
            .filter(on)
            .map(|marker| marker.label.clone());
        let tags = class(index)
            .into_iter()
            .chain(here)
            .chain(aimed)
            .chain(others);
        title(&line.title, tags)
    };
    board.lines.iter().enumerate().map(name).collect()
}

/// Spawns the names of the rows, each in the first free place around its disc, clear of the
/// discs and of the labels of the rings, the selected row and the row under the pointer
/// first. Those two are always named, beside their disc when no place is free. A chart of
/// far things names only its [`FAR_NAMES`] nearest rows, so the names stay apart.
fn labels(
    sheet: &mut ChildSpawnerCommands,
    (board, scope): (&Board, &Scope),
    key: &Key,
    names: &[String],
) {
    let at = |index: usize| pixel(scope.lens, scope.side, scope.spots[index]);
    let half = |index: usize| 0.5 * scope.widths.get(index).copied().unwrap_or(0.0);
    let listed = order(&board.lines, key.marked, scope.lens.zoom >= MOON_NAMES);
    let ask = |index: &usize| {
        (
            at(*index),
            half(*index) + NAME_GAP,
            names[*index].chars().count(),
        )
    };
    let asks: Vec<Plea> = listed.iter().map(ask).collect();
    let most = [FAR_NAMES, MOST_LABELS][usize::from(board.tab == Tab::System)];
    let rooms = place(&asks, &mut blocked(board, scope), (most, |_| true));
    for ((index, ask), found) in listed.iter().zip(&asks).zip(rooms) {
        let marked = key.marked.contains(&Some(*index));
        let beside = marked.then(|| room(ask.0, ask.1, ask.2));
        if let Some(room) = found.or(beside) {
            label_at(sheet, scope.spots[*index], room.min - ask.0, &names[*index]);
        }
    }
}

/// Spawns the discs, each in the colour of its class or of its light when that is known. The
/// one under the pointer is on a halo. The selected one keeps its colour: it is told by its
/// halo and by a thin white ring a little off its edge. A place never visited is dimmed, as
/// its row of the list is, unless it is the selected one.
fn bodies(sheet: &mut ChildSpawnerCommands, (board, scope): (&Board, &Scope), key: &Key) {
    let [chosen, hover] = key.marked;
    for (index, (line, at)) in board.lines.iter().zip(&scope.spots).enumerate() {
        let width = scope.widths.get(index).copied().unwrap_or(system::PLANET);
        let picked = chosen == Some(index);
        if hover == Some(index) && !picked {
            disc(sheet, *at, (width + 2.0 * HALO, theme::FOCUS));
        }
        if picked {
            disc(sheet, *at, (width + 2.0 * HALO, theme::HAIRLINE));
            disc(sheet, *at, (width + 4.0 * RIM, theme::TEXT));
            disc(sheet, *at, (width + 2.0 * RIM, theme::INK));
        }
        let own = scope.paints.get(index).copied().flatten();
        let full = own.unwrap_or(theme::TEXT);
        let lit = line.visited || picked;
        let color = [full.with_alpha(theme::TEXT_2.alpha()), full][usize::from(lit)];
        disc(sheet, *at, (width, color));
    }
}

/// Pixels across of a dot of the line of the course.
const DOT: f32 = 4.0;

/// Spawns the dotted line of the course, from the row the player is at to the row the course
/// leads to, when the chart lists both.
fn course_line(sheet: &mut ChildSpawnerCommands, board: &Board, spots: &[Vec2], key: &Key) {
    let row = |target: Target| board.lines.iter().position(|line| line.target == target);
    let ends = you(&board.lines, board.here).zip(key.course.and_then(row));
    let Some((from, to)) = ends.and_then(|(from, to)| spots.get(from).zip(spots.get(to))) else {
        return;
    };
    for at in route(*from, *to) {
        disc(sheet, at, (DOT, theme::TEXT));
    }
}

/// The diagram and the sheet it is drawn on.
type Drawn<'w, 's> = (
    Query<'w, 's, Entity, With<Sheet>>,
    Query<'w, 's, (), Added<Sheet>>,
);

/// Resources describing the player's course, markers, and star system state.
type Context<'w> = (
    Res<'w, Destination>,
    Res<'w, Markers>,
    Option<Res<'w, Universe>>,
    Option<Res<'w, Clock>>,
);

/// Draws the diagram when the chart, the places of its rows, the zoom, the selection, the
/// body under the pointer or the course changed, or the sheet was just spawned.
pub fn draw(
    (board, scope, desk): (Res<Board>, Res<Scope>, Res<Desk>),
    (course, markers, universe, clock): Context,
    (sheets, fresh): Drawn,
    mut commands: Commands,
    mut last: Local<(Option<Key>, Vec<Vec2>)>,
) {
    let chosen = (desk.pick == Pick::Row).then_some(board.cursor);
    let key = Key {
        tab: board.tab,
        scale: (scope.lens.zoom, scope.side),
        marked: [chosen, desk.hover],
        course: course.0,
    };
    let same = last.0.as_ref() == Some(&key) && last.1 == scope.spots;
    let ready = scope.spots.len() == board.lines.len();
    let Some(sheet) = sheets
        .iter()
        .next()
        .filter(|_| ready && !(same && fresh.is_empty()))
    else {
        return;
    };
    let names = names(&board, (course.0, chosen), &markers);
    commands.entity(sheet).despawn_children();
    commands.entity(sheet).with_children(|sheet| {
        orbits(sheet, &board, &scope.spots, chosen);
        super::small::draw(sheet, &board, universe.as_deref(), clock.as_deref());
        course_line(sheet, &board, &scope.spots, &key);
        bodies(sheet, (&board, &scope), &key);
        labels(sheet, (&board, &scope), &key, &names);
    });
    last.1.clone_from(&scope.spots);
    last.0 = Some(key);
}
