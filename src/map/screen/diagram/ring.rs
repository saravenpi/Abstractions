//! A ring of the diagram: the orbit of a planet or a ring of distance, drawn as one unbroken
//! thin line. It is a round of short filled rectangles that overlap, two pixels thick so that
//! a turned one never thins out to nothing between two pixels. It has no border. A ring of
//! distance carries the distance it stands for at its lowest point, on the fill of the panel.

use std::f32::consts::{FRAC_PI_2, TAU};

use bevy::prelude::*;

use super::spots::rings;
use crate::computer::{Board, Line, Tab, Target, host, is_moon, span, spot};
use crate::ui::units::distance_short;
use crate::ui::{Role, label, theme};

/// Rectangles a ring is drawn with.
pub const SEGMENTS: usize = 96;

/// How much longer than its share of the circle a rectangle is, so that neighbours overlap.
const OVERLAP: f32 = 1.4;

/// Thickness of the line in pixels.
const THICK: f32 = 2.0;

/// Returns the rectangle `index` of a ring, counted from the east: on the circle of its box,
/// turned along it, in `color`. Its length is a share of the box, so the ring stays whole as
/// the diagram zooms.
fn segment(index: usize, color: Color) -> impl Bundle {
    let angle = TAU * index as f32 / SEGMENTS as f32;
    let (sin, cos) = angle.sin_cos();
    let length = 50.0 * TAU / SEGMENTS as f32 * OVERLAP;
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

/// Returns a ring `radius` chart units around the middle of the sheet, in `color`.
pub fn ring(radius: f32, color: Color) -> impl Bundle {
    let (corner, side) = frame(radius);
    let node = Node {
        position_type: PositionType::Absolute,
        left: percent(corner),
        top: percent(corner),
        width: percent(side),
        height: percent(side),
        ..default()
    };
    let parts = (0..SEGMENTS).map(move |index| segment(index, color));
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

/// Spawns the rings: the orbit of each planet of a system, the one of the selected row or of
/// the planet of a selected moon a little brighter, or the rings of distance of a chart of
/// far things, each with the distance it stands for.
pub fn orbits(
    sheet: &mut ChildSpawnerCommands,
    board: &Board,
    spots: &[Vec2],
    chosen: Option<usize>,
) {
    for (radius, words) in marks(board) {
        sheet.spawn(ring(radius, theme::HAIRLINE));
        tag(sheet, radius, &words);
    }
    let planet = |line: &Line| matches!(line.target, Target::Body(_)) && !is_moon(line.target);
    let own = chosen.map(|row| host(&board.lines, row).unwrap_or(row));
    let rows = board.lines.iter().zip(spots).enumerate();
    for (index, (line, at)) in rows.filter(|_| board.tab == Tab::System) {
        let color = [theme::HAIRLINE, theme::TEXT_OFF][usize::from(own == Some(index))];
        if planet(line) {
            sheet.spawn(ring(at.length(), color));
        }
    }
}

#[cfg(test)]
#[path = "ring_tests.rs"]
mod tests;
