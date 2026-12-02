//! The picture of the tree: a link from each node to what it needs, and a cell per node, its
//! tile and its name. Everything stands where [`super::layout`] puts it, scaled by the zoom.
//! The links are lines of the picture, not the edge of anything.

use bevy::prelude::*;

use super::View;
use super::layout::{GAP, TILE, TURN, cell_width, links, spots};
use super::shape::{node_shape, side, tones};
use crate::journey::node::{Node as Achievement, Standing};
use crate::journey::progress::Progress;
use crate::journey::tree;
use crate::ui::{ICON_FONT, Icon, Selected, Tone, frame, label, theme};

/// Thickness in pixels of a link.
pub const LINK: f32 = 2.0;

/// The cell of the node at this index of the tree: a click selects it.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct Cell(pub usize);

/// An icon `size` pixels high in `color`, which no button repaints.
pub fn glyph(icon: Icon, size: f32, color: Color) -> impl Bundle {
    (
        Text::new(icon.glyph()),
        TextFont::from_font_size(size).with_font(ICON_FONT),
        TextColor(color),
        TextLayout::no_wrap(),
    )
}

/// The room of a tile at `zoom`, with the tile of `node` in its middle: every tile takes the
/// same room, so the names line up whatever the size of the tile.
fn slot(node: &Achievement, standing: Standing, zoom: f32) -> impl Bundle {
    let room = Node {
        width: px(TILE * zoom),
        height: px(TILE * zoom),
        flex_shrink: 0.0,
        align_items: AlignItems::Center,
        justify_content: JustifyContent::Center,
        ..default()
    };
    let icon = glyph(node.icon, side(standing, zoom) / 2.0, tones(standing).1);
    (
        room,
        children![(node_shape(standing, zoom), children![icon])],
    )
}

/// The name of `node` beside its tile, with a check once it is done. Under zoom 1 the picture
/// is an overview and shows no name.
fn name(node: &Achievement, standing: Standing, zoom: f32) -> impl Bundle {
    let show = |on: bool| [Display::None, Display::Flex][usize::from(on)];
    let row = Node {
        display: show(zoom >= 1.0),
        align_items: AlignItems::Center,
        column_gap: px(theme::S1),
        overflow: Overflow::clip(),
        ..default()
    };
    let tone = match standing {
        Standing::Locked => Tone::Muted,
        _ => Tone::Plain,
    };
    let check = Node {
        display: show(standing == Standing::Done),
        ..default()
    };
    let done = (glyph(Icon::Check, theme::ICON_SMALL, theme::TEXT), check);
    (
        row,
        children![label(node.name, theme::FONT_SMALL, tone), done],
    )
}

/// The cell of the node at `at`, which stands `standing`, at `spot` of the picture.
fn cell(at: usize, node: &Achievement, standing: Standing, spot: Vec2, view: &View) -> impl Bundle {
    let zoom = view.factor();
    let place = Node {
        position_type: PositionType::Absolute,
        left: px(spot.x * zoom),
        top: px(spot.y * zoom),
        width: px(cell_width(zoom)),
        height: px(TILE * zoom),
        align_items: AlignItems::Center,
        column_gap: px(GAP),
        ..default()
    };
    (
        frame(),
        Selected(view.selected == at),
        Cell(at),
        place,
        children![slot(node, standing, zoom), name(node, standing, zoom)],
    )
}

/// Returns the three straight parts of the link from the cell at `from` to the cell at `to`,
/// at `zoom`: out of the right of the first, down or up before the second, then into its left.
pub fn link(from: Vec2, to: Vec2, zoom: f32) -> [(Vec2, Vec2); 3] {
    let half = Vec2::new(0.0, TILE * zoom / 2.0);
    let start = from * zoom + Vec2::new(cell_width(zoom), 0.0) + half;
    let end = to * zoom + half;
    let turn = end.x - TURN * zoom;
    let (out, into) = (Vec2::new(turn, start.y), Vec2::new(turn, end.y));
    [(start, out), (out, into), (into, end)]
}

/// One straight part of a link, from `from` to `to`, in `fill`.
fn bar(from: Vec2, to: Vec2, fill: Color) -> impl Bundle {
    let (low, high) = (from.min(to), from.max(to));
    let node = Node {
        position_type: PositionType::Absolute,
        left: px(low.x - LINK / 2.0),
        top: px(low.y - LINK / 2.0),
        width: px(high.x - low.x + LINK),
        height: px(high.y - low.y + LINK),
        ..default()
    };
    (node, BackgroundColor(fill), Pickable::IGNORE)
}

/// Spawns the picture under `content`: the links first, so the cells stand over them. A link
/// from a done node is brighter than one from a node still to do.
pub fn draw(content: &mut ChildSpawnerCommands, progress: &Progress, view: &View) {
    let (spots, zoom) = (spots(), view.factor());
    for (from, to) in links() {
        let done = tree::at(from).is_some_and(|node| progress.is_done(node.id));
        let fill = [theme::HAIRLINE, theme::TEXT_2][usize::from(done)];
        for (start, end) in link(spots[from], spots[to], zoom) {
            content.spawn(bar(start, end, fill));
        }
    }
    for (at, node) in tree::nodes().enumerate() {
        content.spawn(cell(at, node, progress.standing(node), spots[at], view));
    }
}
