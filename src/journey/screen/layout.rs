//! Where each node of the tree stands in the picture, worked out from the data: a node is one
//! column to the right of its parent, each leaf takes a row, and a parent stands in the middle
//! of its children. Nothing is placed by hand.

use bevy::math::Vec2;

use crate::journey::tree;
use crate::ui::theme;

/// Pixels from one column of the tree to the next.
pub const DX: f32 = 224.0;

/// Pixels from one row of the tree to the next.
pub const DY: f32 = 56.0;

/// Side in pixels of the tile of a node.
pub const TILE: f32 = theme::S6;

/// Width in pixels of the name beside a tile.
pub const NAME: f32 = 128.0;

/// Pixels between a tile and its name.
pub const GAP: f32 = theme::S2;

/// Pixels a link turns before the cell it reaches.
pub const TURN: f32 = theme::S3;

/// Letters of small text that fit in the name beside a tile.
pub const NAME_CHARS: usize = (NAME / (theme::FONT_SMALL * theme::GLYPH_ASPECT)) as usize;

/// The zooms of the picture, from the whole tree to a close look.
pub const ZOOMS: [f32; 3] = [0.5, 1.0, 1.5];

/// The zoom the screen opens at, as an index of [`ZOOMS`].
pub const USUAL: usize = 1;

/// Returns the index of the parent of the node at `at`: the first of its needs.
pub fn parent(at: usize) -> Option<usize> {
    tree::at(at)?.needs.first().and_then(|id| tree::index(id))
}

/// Returns the indices of the children of the node at `at`, in the order of the tree.
pub fn children(at: usize) -> Vec<usize> {
    (0..tree::len())
        .filter(|child| parent(*child) == Some(at))
        .collect()
}

/// Returns `value` on the nearest multiple of four.
fn snap(value: f32) -> f32 {
    (value / 4.0).round() * 4.0
}

/// Places the node at `at` in column `depth` and everything under it, from the row `row` on,
/// and returns its height in the picture.
fn place(at: usize, depth: usize, row: &mut f32, spots: &mut [Vec2]) -> f32 {
    let below: Vec<f32> = children(at)
        .into_iter()
        .map(|child| place(child, depth + 1, row, spots))
        .collect();
    let y = match (below.first(), below.last()) {
        (Some(first), Some(last)) => snap((first + last) / 2.0),
        _ => {
            *row += DY;
            *row - DY
        }
    };
    spots[at] = Vec2::new(depth as f32 * DX, y);
    y
}

/// Returns the top left corner of the cell of every node, in the order of the tree, at zoom 1.
pub fn spots() -> Vec<Vec2> {
    let mut spots = vec![Vec2::ZERO; tree::len()];
    place(0, 0, &mut 0.0, &mut spots);
    spots
}

/// Returns the width in pixels of a cell at `zoom`: the tile, and its name from zoom 1 up.
pub fn cell_width(zoom: f32) -> f32 {
    match zoom < 1.0 {
        true => TILE * zoom,
        false => TILE * zoom + GAP + NAME,
    }
}

/// Returns every link of the tree as the indices of a needed node and of the node that needs
/// it. The first link of a node comes from its parent.
pub fn links() -> Vec<(usize, usize)> {
    let of = |(at, node): (usize, &'static crate::journey::node::Node)| {
        let from = node.needs.iter().filter_map(|id| tree::index(id));
        from.map(move |from| (from, at))
    };
    tree::nodes().enumerate().flat_map(of).collect()
}

/// Returns the node to select from the one at `from` when the player presses toward `way`:
/// the nearest node in that half of the picture, a node straight ahead before one aside.
pub fn toward(spots: &[Vec2], from: usize, way: Vec2) -> Option<usize> {
    let here = *spots.get(from)?;
    let cost = |spot: Vec2| {
        let by = spot - here;
        let ahead = by.dot(way);
        let aside = (by - ahead * way).length();
        (ahead > 0.0).then_some(ahead + 2.0 * aside)
    };
    let reach = |(at, spot): (usize, &Vec2)| cost(*spot).map(|cost| (at, cost));
    let near = spots.iter().enumerate().filter_map(reach);
    near.min_by(|a, b| a.1.total_cmp(&b.1)).map(|(at, _)| at)
}
