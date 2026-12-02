//! Tests of the layout of the tree: it is worked out from the data, a child stands one column
//! to the right of its parent, no two cells overlap, every place is on the grid, a link turns
//! in the room between two columns, and the arrow keys walk the picture.

use bevy::math::Vec2;

use super::canvas::{LINK, link};
use super::layout::{
    DX, DY, GAP, NAME, TILE, TURN, ZOOMS, cell_width, children, links, parent, spots, toward,
};
use crate::journey::tree;

/// The root stands in the first column, and every other node one column right of its parent.
#[test]
fn a_child_stands_right_of_its_parent() {
    let spots = spots();
    assert_eq!(spots.len(), tree::len());
    assert_eq!(spots[0].x, 0.0);
    for at in 1..tree::len() {
        let above = parent(at).expect("every node but the root has a parent");
        assert_eq!(spots[at].x, spots[above].x + DX, "node {at}");
    }
}

/// A parent stands within the rows of its children, so the tree reads as a tree.
#[test]
fn a_parent_stands_among_its_children() {
    let spots = spots();
    for at in 0..tree::len() {
        let rows: Vec<f32> = children(at).iter().map(|child| spots[*child].y).collect();
        let (Some(first), Some(last)) = (rows.first(), rows.last()) else {
            continue;
        };
        assert!(first <= last, "children of {at} are in order");
        assert!((*first..=*last).contains(&spots[at].y), "node {at}");
    }
}

/// No two cells overlap at any zoom, and every cell keeps room for the turn of its links.
#[test]
fn no_two_cells_overlap() {
    let spots = spots();
    for zoom in ZOOMS {
        let (wide, high) = (cell_width(zoom), TILE * zoom);
        assert!(wide + TURN * zoom + LINK <= DX * zoom, "zoom {zoom}");
        assert!(high <= DY * zoom, "zoom {zoom}");
        for (at, a) in spots.iter().enumerate() {
            for b in &spots[at + 1..] {
                let by = (*a - *b).abs() * zoom;
                assert!(by.x >= wide || by.y >= high, "{a} and {b} at zoom {zoom}");
            }
        }
    }
}

/// Every place and every size is a multiple of four at the usual zoom.
#[test]
fn every_place_is_on_the_grid() {
    for size in [DX, DY, TILE, NAME, GAP, TURN, cell_width(1.0)] {
        assert_eq!(size % 4.0, 0.0, "{size}");
    }
    for spot in spots() {
        assert_eq!((spot.x % 4.0, spot.y % 4.0), (0.0, 0.0), "{spot}");
        assert!(spot.x >= 0.0 && spot.y >= 0.0);
    }
}

/// Every need of the tree is a link, and the first link of a node comes from its parent.
#[test]
fn every_need_is_a_link() {
    let links = links();
    let needs: usize = tree::nodes().map(|node| node.needs.len()).sum();
    assert_eq!(links.len(), needs);
    for at in 1..tree::len() {
        let first = links.iter().find(|(_, to)| *to == at);
        assert_eq!(first.map(|(from, _)| *from), parent(at), "node {at}");
    }
}

/// A link leaves the right of a cell at the height of its tile, turns once in the room before
/// the cell it reaches, and enters that cell at the height of its tile: three straight parts.
#[test]
fn a_link_is_three_straight_parts() {
    let spots = spots();
    for (from, to) in links() {
        for zoom in ZOOMS {
            let parts = link(spots[from], spots[to], zoom);
            let straight = |(a, b): &(Vec2, Vec2)| a.x == b.x || a.y == b.y;
            assert!(parts.iter().all(straight));
            assert_eq!((parts[0].1, parts[1].1), (parts[1].0, parts[2].0));
            assert_eq!(parts[0].0.x, spots[from].x * zoom + cell_width(zoom));
            assert_eq!(parts[2].1.x, spots[to].x * zoom);
            assert_eq!(parts[2].1.y, (spots[to].y + TILE / 2.0) * zoom);
        }
    }
}

/// The arrows walk the picture: right goes to a child, left back to the parent, and from every
/// node at least one arrow leads somewhere.
#[test]
fn the_arrows_walk_the_tree() {
    let spots = spots();
    let right = toward(&spots, 0, Vec2::X).expect("the root has children");
    assert_eq!(parent(right), Some(0));
    assert_eq!(toward(&spots, right, Vec2::NEG_X), Some(0));
    assert_eq!(toward(&spots, 0, Vec2::NEG_X), None);
    for at in 0..tree::len() {
        let ways = [Vec2::X, Vec2::NEG_X, Vec2::Y, Vec2::NEG_Y];
        let moves = ways.iter().filter_map(|way| toward(&spots, at, *way));
        assert!(moves.clone().count() >= 1, "node {at} is stuck");
        assert!(moves.clone().all(|next| next != at));
    }
}
