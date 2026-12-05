//! Drawing the diagram on its sheet: the rings, a disc for each body sized by what it is, a
//! halo around the selected one and the one under the pointer, the dotted line of the course
//! and the names. It is drawn
//! again only when what it shows changed; panning moves the sheet and draws nothing.

use bevy::prelude::*;

use super::ring::ring;
use super::spots::{pixel, rings};
use super::tags::{COURSE, YOU, order, route, title, you};
use super::{Sheet, system};
use crate::computer::{
    Board, Destination, Line, MOST_LABELS, Plea, Tab, Target, distance, host, is_moon, label_at,
    place, room, span, spot,
};
use crate::map::screen::desk::{Desk, Pick, Scope};
use crate::map::spots::row_of;
use crate::menus::{Marker, MarkerKind, Markers};
use crate::ui::theme;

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

/// Spawns the rings: the orbit of each planet of a system, the one of the selected row or of
/// the planet of a selected moon a little brighter, or the rings of distance of a chart of
/// far things, each named with the distance it stands for.
fn orbits(sheet: &mut ChildSpawnerCommands, board: &Board, spots: &[Vec2], chosen: Option<usize>) {
    if board.tab == Tab::System {
        let planet = |line: &Line| matches!(line.target, Target::Body(_)) && !is_moon(line.target);
        let own = chosen.map(|row| host(&board.lines, row).unwrap_or(row));
        for (index, (line, at)) in board.lines.iter().zip(spots).enumerate() {
            let color = [theme::HAIRLINE, theme::TEXT_OFF][usize::from(own == Some(index))];
            if planet(line) {
                sheet.spawn(ring(at.length(), color));
            }
        }
        return;
    }
    let Some(span) = span(board.tab, &board.lines, board.ship) else {
        return;
    };
    for radius in rings() {
        sheet.spawn(ring(radius, theme::HAIRLINE));
        let far = distance(f64::from(radius) * span);
        let corner = Vec2::new(theme::S1, theme::S1);
        label_at(sheet, Vec2::new(0.0, radius), corner, &far);
    }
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

/// Spawns the names of the rows, each in the first free place around its disc, the selected
/// row and the row under the pointer first. Those two are always named, beside their disc
/// when no place is free.
fn labels(
    sheet: &mut ChildSpawnerCommands,
    (board, scope): (&Board, &Scope),
    key: &Key,
    names: &[String],
) {
    let at = |index: usize| pixel(scope.lens, scope.side, scope.spots[index]);
    let half = |index: usize| 0.5 * scope.widths.get(index).copied().unwrap_or(0.0);
    let square = |index: usize| Rect::from_center_half_size(at(index), Vec2::splat(half(index)));
    let listed = order(&board.lines, key.marked, scope.lens.zoom >= MOON_NAMES);
    let ask = |index: &usize| {
        (
            at(*index),
            half(*index) + NAME_GAP,
            names[*index].chars().count(),
        )
    };
    let asks: Vec<Plea> = listed.iter().map(ask).collect();
    let mut taken: Vec<Rect> = (0..scope.spots.len()).map(square).collect();
    let rooms = place(&asks, &mut taken, (MOST_LABELS, |_| true));
    for ((index, ask), found) in listed.iter().zip(&asks).zip(rooms) {
        let marked = key.marked.contains(&Some(*index));
        let beside = marked.then(|| room(ask.0, ask.1, ask.2));
        if let Some(room) = found.or(beside) {
            label_at(sheet, scope.spots[*index], room.min - ask.0, &names[*index]);
        }
    }
}

/// Spawns the discs, each in the colour of its class when its record is known, the selected
/// one and the one under the pointer each on a halo. A place never visited is dimmed, as its
/// row of the list is.
fn bodies(sheet: &mut ChildSpawnerCommands, (board, scope): (&Board, &Scope), key: &Key) {
    let [chosen, hover] = key.marked;
    for (index, (line, at)) in board.lines.iter().zip(&scope.spots).enumerate() {
        let width = scope.widths.get(index).copied().unwrap_or(system::PLANET);
        if hover == Some(index) && chosen != hover {
            disc(sheet, *at, (width + 2.0 * HALO, theme::FOCUS));
        }
        if chosen == Some(index) {
            disc(sheet, *at, (width + 2.0 * HALO, theme::HAIRLINE));
        }
        let own = scope.paints.get(index).copied().flatten();
        let full = own.unwrap_or(theme::TEXT);
        let color = [full.with_alpha(theme::TEXT_2.alpha()), full][usize::from(line.visited)];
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

/// Draws the diagram when the chart, the places of its rows, the zoom, the selection, the
/// body under the pointer or the course changed, or the sheet was just spawned.
pub fn draw(
    (board, scope, desk): (Res<Board>, Res<Scope>, Res<Desk>),
    (course, markers): (Res<Destination>, Res<Markers>),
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
        course_line(sheet, &board, &scope.spots, &key);
        bodies(sheet, (&board, &scope), &key);
        labels(sheet, (&board, &scope), &key, &names);
    });
    last.1.clone_from(&scope.spots);
    last.0 = Some(key);
}
