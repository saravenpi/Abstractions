//! The two ways a near plant grows a surface: the tube, a round skin stretched along a path, for trunks,
//! branches, ribbed succulents, caps and fruit; and the card, a bent strip that shows one leaf tile.

use std::f32::consts::{PI, TAU};

use bevy::prelude::*;

use super::sheet::Sheet;
use crate::world::propmesh::cover::{Bark, Leaf, bark_v, centre, tile};

/// Girths of a tube one repeat of its bark runs along it: the band of a bark is eight times as long as it
/// goes round.
const LONG: f32 = 8.0;

/// Share of its own facing a card keeps in its normals; the rest swells from the middle of its crown.
const FLAT: f32 = 0.45;

/// What a tube wears.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Skin {
    /// A bark, wrapped once round the tube.
    Bark(Bark),
    /// No relief: the plain tile.
    Plain,
}

/// A tube to stretch.
pub struct Pipe<'a> {
    /// The middle of each ring, foot first.
    pub path: &'a [Vec3],
    /// The radius of each ring in metres.
    pub radii: &'a [f32],
    /// Corners round a ring.
    pub sides: usize,
    /// What it wears.
    pub skin: Skin,
    /// Linear RGB.
    pub colour: [f32; 3],
    /// Ribs round it, their depth as a share of the radius, and the ring by which they fade out: 0 keeps
    /// them the whole way.
    pub ribs: (u32, f32, usize),
}

/// Where one ring of a tube stands.
struct Turn {
    /// Unit direction of the path.
    along: Vec3,
    /// Unit direction of the first corner from the middle.
    across: Vec3,
    /// Metres the radius grows per metre of path.
    slope: f32,
    /// Atlas `u` of the ring.
    u: f32,
}

/// Adds ring `row` of `pipe`, standing as `at` says: one corner more than its sides, so the bark wraps.
fn ring(sheet: &mut Sheet, pipe: &Pipe, row: usize, at: &Turn) {
    let n = pipe.sides.max(3);
    let wide = at.along.cross(at.across);
    let (count, depth, rows) = pipe.ribs;
    let fade = match rows {
        0 => 1.0,
        _ => (1.0 - row as f32 / rows as f32).max(0.0),
    };
    for column in 0..=n {
        let turn = column as f32 / n as f32;
        let a = turn * TAU;
        let out = at.across * a.cos() + wide * a.sin();
        let around = wide * a.cos() - at.across * a.sin();
        let reach = pipe.radii[row] * (1.0 + depth * fade * (a * count as f32).cos());
        let uv = match pipe.skin {
            Skin::Bark(bark) => [at.u, bark_v(bark, turn)],
            Skin::Plain => centre(Leaf::Plain),
        };
        let frame = [out - at.along * at.slope, at.along, around];
        sheet.corner(pipe.path[row] + out * reach, frame, uv, pipe.colour);
    }
}

/// Adds the tube of `pipe` to `sheet`, facing away from its path. A ring of almost no radius closes an end.
pub fn tube(sheet: &mut Sheet, pipe: &Pipe) {
    let (rows, columns) = (pipe.path.len(), pipe.sides.max(3) as u32 + 1);
    if rows < 2 || pipe.radii.len() != rows {
        return;
    }
    let first = sheet.points.len() as u32;
    let girth = TAU * pipe.radii[0].max(1e-3) * LONG;
    let start = (pipe.path[1] - pipe.path[0]).normalize_or(Vec3::Y);
    let (mut across, mut metres) = (start.any_orthonormal_vector(), 0.0);
    for row in 0..rows {
        let (before, after) = (row.saturating_sub(1), (row + 1).min(rows - 1));
        let span = pipe.path[after] - pipe.path[before];
        let along = span.normalize_or(start);
        across = across
            .reject_from(along)
            .normalize_or(along.any_orthonormal_vector());
        metres += pipe.path[row].distance(pipe.path[before]);
        let slope = (pipe.radii[after] - pipe.radii[before]) / span.length().max(1e-4);
        let at = Turn {
            along,
            across,
            slope,
            u: metres / girth,
        };
        ring(sheet, pipe, row, &at);
    }
    for a in (0..rows as u32 - 1).flat_map(|row| (0..columns - 1).map(move |c| row * columns + c)) {
        let (a, b) = (first + a, first + a + columns);
        sheet.quad([a, a + 1, b + 1, b]);
    }
}

/// Adds a plain ball of `radius` metres round `at` in `colour`, its poles along `up`.
pub fn ball(sheet: &mut Sheet, at: Vec3, (radius, up): (f32, Vec3), colour: [f32; 3]) {
    let shares = [0.04, 0.27, 0.5, 0.73, 0.96];
    let path = shares.map(|t: f32| at - up * radius * (PI * t).cos());
    let radii = shares.map(|t: f32| radius * (PI * t).sin());
    let pipe = Pipe {
        path: &path,
        radii: &radii,
        sides: 7,
        skin: Skin::Plain,
        colour,
        ribs: (0, 0.0, 0),
    };
    tube(sheet, &pipe);
}

/// A card to lay: a strip that shows one leaf tile from its foot to its tip.
pub struct Card {
    /// Its foot.
    pub from: Vec3,
    /// From its foot to its tip, before it bends.
    pub along: Vec3,
    /// From its middle line to one edge.
    pub side: Vec3,
    /// How far its tip is moved, the bend growing with the square of the way along.
    pub bend: Vec3,
    /// The tile it shows.
    pub leaf: Leaf,
    /// Linear RGB.
    pub colour: [f32; 3],
    /// The point its normals swell from, so a crown of cards shades as one volume.
    pub puff: Vec3,
    /// Spans along it: one is flat, more follow the bend.
    pub rows: usize,
}

/// Returns the phase, 0 to 1, of the sway of a card whose foot is at `foot`: the same for the same foot.
fn phase(foot: Vec3) -> f32 {
    let mixed = foot.dot(Vec3::new(12.9898, 78.233, 37.719)).sin() * 43_758.547;
    mixed.rem_euclid(1.0).min(0.999)
}

/// Adds `card` to `sheet`: two corners per row, shaded the same on both faces. A corner sways further the
/// further up the card it is, by the square of the way, so the foot of a card stays on its twig.
pub fn card(sheet: &mut Sheet, card: &Card) {
    let [u0, v0, u1, v1] = tile(card.leaf);
    let rows = card.rows.max(1);
    let first = sheet.points.len() as u32;
    let face = card.side.cross(card.along).normalize_or(Vec3::Y);
    let (reach, phase) = (card.along.length(), phase(card.from));
    for row in 0..=rows {
        let t = row as f32 / rows as f32;
        let middle = card.from + card.along * t + card.bend * t * t;
        let ahead = card.along + card.bend * 2.0 * t;
        for (side, v) in [(-1.0, v0), (1.0, v1)] {
            let at = middle + card.side * side;
            let swell = (at - card.puff).normalize_or(face);
            let lean = if face.dot(swell) < 0.0 { -face } else { face };
            let frame = [swell + lean * FLAT, ahead, card.side];
            sheet.corner(at, frame, [u0 + (u1 - u0) * t, v], card.colour);
            sheet.swing([t * t * reach, phase]);
        }
    }
    for a in (0..rows as u32).map(|row| first + 2 * row) {
        sheet.quad([a, a + 1, a + 3, a + 2]);
    }
}
