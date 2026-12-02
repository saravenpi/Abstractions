//! The preview of the crosshair on the settings page: the dot and its ticks as the game draws
//! them, at the size and in the colour chosen, on the three grounds they must read over. It
//! follows the two crosshair rows as they step.
//!
//! The preview is a picture, as the map is: its grounds are not theme tokens and its pieces are
//! sized by the player, so every node of it is [`Painted`] and the rule tests of the pages skip
//! it.

use bevy::prelude::*;

use crate::settings::{Crosshair, Persistent, Settings};
use crate::ui::crosshair::{Painted, Part, centre, drawn};
use crate::ui::theme;

/// The grounds of the preview: a bright sky, water and a dark cave.
pub const GROUNDS: [Color; 3] = [
    Color::srgb(0.78, 0.89, 1.0),
    Color::srgb(0.10, 0.36, 0.48),
    Color::srgb(0.03, 0.03, 0.04),
];

/// Height of the preview, in pixels: the crosshair at its largest with a margin around it.
pub const HEIGHT: f32 = 160.0;

/// The pieces the preview shows: the dot and the four ticks, with nothing in reach.
const PIECES: [Part; 5] = [
    Part::Dot,
    Part::Tick(0),
    Part::Tick(1),
    Part::Tick(2),
    Part::Tick(3),
];

/// One ground with the crosshair at its centre, drawn with the default options until [`paint`]
/// gives it those of the player.
fn tile(ground: Color) -> impl Bundle {
    let node = Node {
        height: percent(100),
        flex_grow: 1.0,
        flex_basis: px(0),
        min_width: px(0),
        overflow: Overflow::clip(),
        ..default()
    };
    let piece = |part: Part| (part, Painted, drawn(part, Crosshair::default(), false));
    let pieces = Children::spawn(SpawnIter(PIECES.into_iter().map(piece)));
    (
        Painted,
        node,
        BackgroundColor(ground),
        children![(centre(), pieces)],
    )
}

/// The preview: the three grounds side by side over the crosshair rows, as wide as a row.
pub fn picture() -> impl Bundle {
    let node = Node {
        width: percent(100),
        height: px(HEIGHT),
        flex_shrink: 0.0,
        column_gap: px(theme::S2),
        padding: UiRect::horizontal(px(theme::INSET)),
        margin: UiRect::bottom(px(theme::S2)),
        ..default()
    };
    (
        node,
        Children::spawn(SpawnIter(GROUNDS.into_iter().map(tile))),
    )
}

/// The pieces of the preview: not those of the crosshair over the world.
type Pieces<'w, 's> = Query<
    'w,
    's,
    (
        &'static Part,
        &'static mut Node,
        &'static mut BackgroundColor,
        &'static mut Outline,
    ),
    With<Painted>,
>;

/// Draws the preview at the size and in the colour of the settings. Does nothing while nothing
/// changed.
pub(super) fn paint(
    settings: Res<Persistent<Settings>>,
    fresh: Query<(), (Added<Part>, With<Painted>)>,
    mut pieces: Pieces,
) {
    if !(settings.is_changed() || !fresh.is_empty()) {
        return;
    }
    let look = settings.gameplay.crosshair;
    for (part, mut node, mut back, mut line) in &mut pieces {
        let (place, fill, edge) = drawn(*part, look, false);
        node.set_if_neq(place);
        back.set_if_neq(fill);
        line.set_if_neq(edge);
    }
}
