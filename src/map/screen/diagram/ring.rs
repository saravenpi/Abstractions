//! A ring of the diagram: the orbit of a planet or a ring of distance. It is a round of short
//! filled rectangles, two pixels thick so that a turned one never thins out to nothing between
//! two pixels. It has no border. An orbit is one unbroken line, its rectangles overlapping, in
//! a quiet tone. A ring of distance is dashed, its rectangles apart, in a quieter tone still,
//! and carries the distance it stands for at its lowest point, on the fill of the panel. The
//! bodies stay the brightest things of the diagram.

use std::f32::consts::{FRAC_PI_2, TAU};

use bevy::prelude::*;

use super::spots::rings;
use crate::computer::{Board, Line, Tab, Target, host, is_moon, span, spot};
use crate::ui::units::distance_short;
use crate::ui::{Role, label, theme};

/// Rectangles a ring is drawn with.
pub const SEGMENTS: usize = 96;

/// How much longer than its share of the circle a rectangle of an orbit is, so that
/// neighbours overlap.
const OVERLAP: f32 = 1.4;

/// How long a dash of a ring of distance is, as a share of its share of the circle: the rest
/// is the gap to the next dash.
const DASH: f32 = 0.5;

/// Tone of the orbit of a planet: a quiet white, under every disc.
pub const ORBIT: Color = Color::srgba(1.0, 1.0, 1.0, 0.16);

/// Tone of the orbit of the selected planet, or of the planet of a selected moon.
pub const ORBIT_CHOSEN: Color = Color::srgba(1.0, 1.0, 1.0, 0.3);

/// Tone of a ring of distance: quieter than an orbit, so it never reads as one.
pub const DISTANCE: Color = Color::srgba(1.0, 1.0, 1.0, 0.1);

/// What a ring of the diagram stands for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// The orbit of a planet around its star, on a system diagram.
    Orbit,
    /// A distance from the middle of a chart of far things.
    Distance,
}

/// Thickness of the line in pixels.
const THICK: f32 = 2.0;

/// Returns the rectangle `index` of a ring, counted from the east: on the circle of its box,
/// turned along it, in `color`, `stretch` times its share of the circle long. Its length is a
/// share of the box, so the ring keeps its look as the diagram zooms.
fn segment(index: usize, stretch: f32, color: Color) -> impl Bundle {
    let angle = TAU * index as f32 / SEGMENTS as f32;
    let (sin, cos) = angle.sin_cos();
    let length = 50.0 * TAU / SEGMENTS as f32 * stretch;
    let node = Node {
        position_type: PositionType::Absolute,
        left: percent(50.0 + 50.0 * cos),
        top: percent(50.0 - 50.0 * sin),
        width: percent(length),
        height: px(THICK),
        margin: UiRect {
            left: percent(-0.5 * length),
            top: px(-0.5 * THICK),
            ..default()
        },
        ..default()
    };
    let turn = UiTransform::from_rotation(Rot2::radians(-angle - FRAC_PI_2));
    (node, turn, BackgroundColor(color))
}

/// Returns the share of the sheet, in percent, where the box of a ring of `radius` chart
/// units around the middle starts, and how wide the box is.
pub fn frame(radius: f32) -> (f32, f32) {
    ((0.5 - 0.5 * radius) * 100.0, radius * 100.0)
}

/// Returns a ring of `kind` `radius` chart units around the middle of the sheet, in `color`.
pub fn ring(radius: f32, kind: Kind, color: Color) -> impl Bundle {
    let (corner, side) = frame(radius);
    let node = Node {
        position_type: PositionType::Absolute,
        left: percent(corner),
        top: percent(corner),
        width: percent(side),
        height: percent(side),
        ..default()
    };
    let stretch = [OVERLAP, DASH][usize::from(kind == Kind::Distance)];
    let parts = (0..SEGMENTS).map(move |index| segment(index, stretch, color));
    (node, Children::spawn(SpawnIter(parts)))
}

/// Returns each ring of distance of the chart of `board`: its radius in chart units and the
/// distance it stands for, with the short unit names. Nothing for a system, which is not to
/// scale.
pub fn marks(board: &Board) -> Vec<(f32, String)> {
    let span = span(board.tab, &board.lines, board.ship);
    let named =
        |span: f64| rings().map(|radius| (radius, distance_short(f64::from(radius) * span)));
    span.map(named).into_iter().flatten().collect()
}

/// Returns the width and the height in pixels of the label of a ring that says `words`.
pub fn tag_size(words: &str) -> Vec2 {
    let wide = words.chars().count() as f32 * Role::Small.glyph();
    Vec2::new(wide + 2.0 * theme::S1, Role::Small.line())
}

/// Spawns the label of the ring of `radius` chart units: `words` in secondary text, centred on
/// the lowest point of the ring, always the same place, on the fill of the panel so the line
/// of the ring does not cross them.
fn tag(sheet: &mut ChildSpawnerCommands, radius: f32, words: &str) {
    let size = tag_size(words);
    let node = Node {
        justify_content: JustifyContent::Center,
        align_items: AlignItems::Center,
        ..spot(Vec2::new(0.0, -radius), -0.5 * size, size)
    };
    let said = label(words.to_string(), Role::Small, theme::TEXT_2);
    sheet.spawn((node, BackgroundColor(theme::PANEL), children![said]));
}

/// Returns each ring the chart of `board` shows, with its radius in chart units, its kind and
/// its tone: the rings of distance of a chart of far things, or the orbit of each planet of a
/// system, the one of the row `chosen` or of the planet of a chosen moon a little brighter.
pub fn rounds(board: &Board, spots: &[Vec2], chosen: Option<usize>) -> Vec<(f32, Kind, Color)> {
    let far = marks(board)
        .into_iter()
        .map(|(radius, _)| (radius, Kind::Distance, DISTANCE));
    let own = chosen.map(|row| host(&board.lines, row).unwrap_or(row));
    let planet = |line: &Line| matches!(line.target, Target::Body(_)) && !is_moon(line.target);
    let orbit = |(index, (line, at)): (usize, (&Line, &Vec2))| {
        let color = [ORBIT, ORBIT_CHOSEN][usize::from(own == Some(index))];
        (board.tab == Tab::System && planet(line)).then_some((at.length(), Kind::Orbit, color))
    };
    let near = board.lines.iter().zip(spots).enumerate().filter_map(orbit);
    far.chain(near).collect()
}

/// Spawns the rings of [`rounds`], then the label of each ring of distance over them.
pub fn orbits(
    sheet: &mut ChildSpawnerCommands,
    board: &Board,
    spots: &[Vec2],
    chosen: Option<usize>,
) {
    for (radius, kind, color) in rounds(board, spots, chosen) {
        sheet.spawn(ring(radius, kind, color));
    }
    for (radius, words) in marks(board) {
        tag(sheet, radius, &words);
    }
}

#[cfg(test)]
#[path = "ring_tests.rs"]
mod tests;
