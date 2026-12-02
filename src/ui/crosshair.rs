//! The crosshair picture: the dot at the centre of the view, the four ticks around it while a
//! tool is drawn and the four corners of the hit mark. The game, the HUD and the preview of the
//! settings all draw it from here, at the size and in the colour the player chose.
//!
//! Every measure is given at 100 percent, in pixels from the centre, and a size multiplies them
//! all. The measures are even, so every size of `settings::Crosshair::SIZES` keeps every width
//! and length whole. A piece of odd width then sits half a pixel off the centre, as every other
//! piece does, and the layout rounds them all to the same side.

mod paint;
#[cfg(test)]
mod tests;

pub use paint::{CYAN, EDGE, GREEN, MAGENTA, YELLOW, base, drawn, edge, tone};

use bevy::prelude::*;

/// Side of the dot, in pixels.
const DOT: f32 = 2.0;

/// Thickness and length of a tick, in pixels.
const TICK: (f32, f32) = (2.0, 8.0);

/// Pixels from the centre to a tick with nothing in reach, and with an animal in reach.
const GAP: (f32, f32) = (16.0, 8.0);

/// Side of a corner of the hit mark, and its pixels from the centre along each axis.
const CORNER: (f32, f32) = (4.0, 12.0);

/// Marks a node of a crosshair picture on a page: a piece of the crosshair, or a ground it is
/// previewed on. Its size, its colour and its edge belong to the picture and to the player, not
/// to the theme, as colour is free in the map picture. The rule tests of the pages skip it.
#[derive(Component, Debug, Clone, Copy, Default)]
pub struct Painted;

/// One piece of the crosshair.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub enum Part {
    /// The dot at the centre.
    Dot,
    /// A tick: `0` up, `1` right, `2` down, `3` left.
    Tick(usize),
    /// A corner of the hit mark: `0` up left, then clockwise.
    Corner(usize),
}

impl Part {
    /// Returns the left, top, width and height of the piece from the centre, every measure
    /// multiplied by `scale`. A tick is `close` to the centre while an animal is in reach.
    pub fn place(self, scale: f32, close: bool) -> [f32; 4] {
        let whole = match self {
            Part::Dot => [-DOT / 2.0, -DOT / 2.0, DOT, DOT],
            Part::Tick(k) => tick(k, [GAP.0, GAP.1][usize::from(close)]),
            Part::Corner(k) => corner(k),
        };
        whole.map(|measure| measure * scale)
    }
}

/// Returns the left, top, width and height of tick `k` at `gap` pixels from the centre.
fn tick(k: usize, gap: f32) -> [f32; 4] {
    let (thin, long) = TICK;
    match k {
        0 => [-thin / 2.0, -gap - long, thin, long],
        1 => [gap, -thin / 2.0, long, thin],
        2 => [-thin / 2.0, gap, thin, long],
        _ => [-gap - long, -thin / 2.0, long, thin],
    }
}

/// Returns the left, top, width and height of corner `k` of the hit mark.
fn corner(k: usize) -> [f32; 4] {
    let (side, out) = CORNER;
    let (x, y) = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)][k % 4];
    [x * out - side / 2.0, y * out - side / 2.0, side, side]
}

/// Returns a node at `left`, `top` from the centre of `width` by `height` pixels.
pub fn at([left, top, width, height]: [f32; 4]) -> Node {
    Node {
        position_type: PositionType::Absolute,
        left: px(left),
        top: px(top),
        width: px(width),
        height: px(height),
        ..default()
    }
}

/// Returns the point at the centre of its parent that holds the pieces of a crosshair.
pub fn centre() -> Node {
    Node {
        position_type: PositionType::Absolute,
        left: percent(50),
        top: percent(50),
        width: px(0),
        height: px(0),
        ..default()
    }
}

/// Returns the pixels from the centre to the far end of a tick at its widest, at `scale`.
pub fn reach(scale: f32) -> f32 {
    (GAP.0 + TICK.1) * scale
}
