//! The pieces every section of the side panel is built from: its heading with an icon and spaced
//! capitals, the row of the heading, the node of a row of its list, the icon of each kind of
//! place, the list of the panel, the details of the selection and the legend of the keys.
//!
//! A row reaches a few pixels past the text column on both sides, so its words line up with the
//! headings while the tint of a lit or selected row frames them.

use bevy::prelude::*;
use bevy::text::LetterSpacing;

use super::layout::{CARD_HEAD, LEGEND, SECTION_GAP};
use super::readout::PlaceCard;
use super::route::Target;
use crate::ui::{
    HINT_GAP, Icon, KeyLine, Legend, Role, Tone, bound, icon, key_hint, scroll_area, text, theme,
};

/// The heading of a section of the side panel: its icon and its name in white spaced capitals.
/// The section keeps [`theme::GAP_S`] under it.
pub fn heading(symbol: Icon, name: &str) -> impl Bundle {
    let node = Node {
        align_items: AlignItems::Center,
        column_gap: px(theme::S2),
        flex_shrink: 0.0,
        ..default()
    };
    let named = (
        text(name.to_uppercase(), Role::Small, theme::TEXT),
        TextLayout::no_wrap(),
        LetterSpacing::Px(theme::CAPS_SPACING),
    );
    (node, children![icon(symbol, Tone::Plain), named])
}

/// The row of the heading of a section, with what it holds at its right end and the room under
/// it.
pub fn heading_row() -> Node {
    Node {
        width: percent(100),
        justify_content: JustifyContent::SpaceBetween,
        align_items: AlignItems::Center,
        column_gap: px(theme::GAP_S),
        margin: UiRect::bottom(px(theme::GAP_S)),
        flex_shrink: 0.0,
        ..default()
    }
}

/// The node of one row of a list of the side panel, `height` pixels tall, whose content starts
/// on the text column.
pub fn row_node(height: f32) -> Node {
    Node {
        height: px(height),
        flex_shrink: 0.0,
        align_items: AlignItems::Center,
        column_gap: px(theme::GAP_XS),
        margin: UiRect::horizontal(px(-theme::GAP_XS)),
        padding: UiRect::horizontal(px(theme::GAP_XS)),
        overflow: Overflow::clip(),
        ..default()
    }
}

/// The keys of the map at the foot of the panel, each after what it does, in a row that wraps
/// to the lines the panel keeps for it. The pin key follows its binding and the layout of the
/// player.
pub fn legend() -> impl Bundle {
    let node = Node {
        width: percent(100),
        flex_shrink: 0.0,
        ..default()
    };
    let row = Node {
        align_items: AlignItems::Center,
        flex_wrap: FlexWrap::Wrap,
        column_gap: px(HINT_GAP),
        row_gap: px(theme::S1),
        ..default()
    };
    let pin = KeyLine::new("{}", [bound(|keys| keys.waypoint)]);
    let hint = |at: usize| key_hint(LEGEND[at].0, LEGEND[at].1);
    let pairs = children![
        hint(0),
        key_hint(LEGEND[1].0, pin),
        hint(2),
        hint(3),
        hint(4),
        hint(5),
        hint(6),
        hint(7),
        hint(8),
        hint(9),
        hint(10),
    ];
    (node, children![(Legend, row, pairs)])
}

/// Returns the icon of what a place is: a star, a planet, a moon or a galaxy.
pub fn kind(target: Target) -> Icon {
    match target {
        Target::Star(_) => Icon::Star,
        Target::Body(body) if body.is_moon() => Icon::Moon,
        Target::Body(_) => Icon::Planet,
        Target::Galaxy(_) => Icon::Galaxy,
    }
}

/// The one list of the panel, which scrolls and takes two thirds of the room the panel has
/// left: the places the search finds, first, under its box, then where the player, home and
/// the ship are, the pins and the players, groups apart.
pub(super) fn body() -> impl Bundle {
    let room = Node {
        width: percent(100),
        flex_direction: FlexDirection::Column,
        flex_grow: 2.0,
        flex_basis: px(0),
        min_height: px(0),
        ..default()
    };
    let node = Node {
        width: percent(100),
        flex_direction: FlexDirection::Column,
        flex_shrink: 0.0,
        row_gap: px(SECTION_GAP),
        ..default()
    };
    let parts = children![
        super::results::places(),
        crate::map::here(),
        crate::map::pins(),
        crate::map::players()
    ];
    (room, children![scroll_area(children![(node, parts)])])
}

/// The details of the one selection, under the list: the head of the card of a place with its
/// Go button, or the card of a pin, and the facts of the place, which scroll.
pub(super) fn details() -> impl Bundle {
    let node = Node {
        width: percent(100),
        flex_direction: FlexDirection::Column,
        flex_grow: 1.0,
        flex_basis: px(CARD_HEAD + theme::S2),
        min_height: px(0),
        row_gap: px(theme::S2),
        ..default()
    };
    let head = Node {
        width: percent(100),
        flex_direction: FlexDirection::Column,
        flex_shrink: 0.0,
        ..default()
    };
    let facts = scroll_area(children![super::readout::facts()]);
    (
        node,
        children![
            (PlaceCard, head, children![super::readout::card()]),
            crate::map::pin_card(),
            (PlaceCard, facts),
        ],
    )
}
