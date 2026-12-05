//! The pieces a chart is drawn with, on the map screen and on the minimap: the marks of a body,
//! an orbit, a frame and a name.
//!
//! The marks are plain squares on the translucent panel of the map, like the rest of the interface. They sit on
//! a sheet at a share of its width and height, so zooming and panning move and size the
//! sheet alone and every mark keeps its size in pixels. A planet whose record is known is
//! drawn as the mark of its class.

use bevy::prelude::*;

use super::chart::{GRID, mark};
use super::moons::is_moon;
use super::orbits::{cell, circle};
use super::route::Target;
use crate::ui::{Role, text, theme};
use crate::universe::PlanetSpec;

/// Width and height of the map in the units the lens counts in. The map is drawn at the size
/// the window leaves it, and its pixels are shares of that size.
pub const SIZE: f32 = 240.0;

/// Returns a node of `size` pixels whose top left corner is `corner` pixels away from the
/// chart point `at`.
pub fn spot(at: Vec2, corner: Vec2, size: Vec2) -> Node {
    let share = (Vec2::new(at.x, -at.y) * 0.5 + 0.5) * 100.0;
    Node {
        position_type: PositionType::Absolute,
        left: percent(share.x),
        top: percent(share.y),
        margin: UiRect {
            left: px(corner.x),
            top: px(corner.y),
            ..default()
        },
        width: px(size.x),
        height: px(size.y),
        ..default()
    }
}

/// Share of its colour a frame is laid in: a faint square of tone, not a line.
const FRAME_TONE: f32 = 0.25;

/// Spawns a faint square `side` pixels wide in `color` around the chart point `at`, which
/// marks it by tone rather than by an outline.
pub fn frame(sheet: &mut ChildSpawnerCommands, at: Vec2, (side, color): (f32, Color)) {
    let node = spot(at, Vec2::splat(-0.5 * side), Vec2::splat(side));
    let tone = color.with_alpha(color.alpha() * FRAME_TONE);
    sheet.spawn((node, BackgroundColor(tone)));
}

/// Spawns `title` with the top left corner of its words `corner` pixels away from the chart
/// point `at`.
pub fn label_at(sheet: &mut ChildSpawnerCommands, at: Vec2, corner: Vec2, title: &str) {
    let node = Node {
        width: auto(),
        height: auto(),
        ..spot(at, corner, Vec2::ZERO)
    };
    let words = text(title, Role::Small, theme::TEXT);
    sheet.spawn((node, words, TextLayout::no_wrap()));
}

/// Spawns a star, a galaxy or a planet at `at` in `color`: a square `side` pixels wide, or
/// the mark of the class of `world` when its record is known, on cells half as wide, or
/// wider for a gas giant.
pub fn body(
    sheet: &mut ChildSpawnerCommands,
    at: Vec2,
    (side, color): (f32, Color),
    world: Option<&PlanetSpec>,
) {
    let Some(planet) = world else {
        let node = spot(at, Vec2::splat(-0.5 * side), Vec2::splat(side));
        sheet.spawn((node, BackgroundColor(color)));
        return;
    };
    let unit = cell(side, planet);
    let corner = Vec2::splat(-0.5 * unit * f32::from(GRID));
    for [x, y, w, h] in mark(planet.record.class).iter().copied() {
        let from = corner + Vec2::new(f32::from(x), f32::from(y)) * unit;
        let size = Vec2::new(f32::from(w), f32::from(h)) * unit;
        sheet.spawn((spot(at, from, size), BackgroundColor(color)));
    }
}

/// Returns the hairline of an orbit `radius` chart units around the middle of the chart. It
/// is the one round thing of the interface: an orbit is a circle.
pub fn ring(radius: f32) -> impl Bundle {
    circle(Vec2::ZERO, radius)
}

/// Returns the side in pixels of the mark of a star, a planet or a galaxy on a small chart,
/// larger while it is under the cursor or the pointer. A star is drawn larger than the planets
/// around it, and a planet larger than its moons.
pub fn side(target: Target, under: bool) -> f32 {
    match (target, is_moon(target), under) {
        (Target::Star(_), _, false) => 8.0,
        (Target::Star(_), _, true) => 10.0,
        (_, true, false) => 3.0,
        (_, true, true) => 6.0,
        (_, false, false) => 4.0,
        (_, false, true) => 8.0,
    }
}
