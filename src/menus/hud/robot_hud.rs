//! The robot condition corner, at the bottom left under the instruments: a figure of the ten
//! body parts, each a faint track filled from the bottom by its health, then HUD lines that
//! name the worst part, the shield, the stamina and the armor in words. It has no box and no
//! border, and it shows nothing while the body is whole, rested and the shield full. Spent
//! stamina alone shows its meter alone, and the corner fades in and out.
//!
//! ```text
//!   figure        ten tracks, filled in TEXT, WARN under half, DANGER under a quarter
//! ! Left arm 22%  the worst part, under half; the icon under a quarter
//! Shield [###--]  Recharging
//! Stamina [#----] Winded
//! Armour 82%
//! ```

mod figure;
mod write;

use bevy::prelude::*;

use super::context::Element;
use super::fade::{Quiet, gate};
use crate::condition::Part;
use crate::ui::{Icon, METER, Role, Tone, icon_sized, text, theme};

/// Width of the shield and stamina meters, in pixels: two columns of the grid.
const SHIELD_METER: f32 = theme::span(2);

/// The pieces of the shield line: the row, the fill of its meter and its word.
const SHIELD: (Piece, Piece, Words) = (Piece::ShieldRow, Piece::ShieldFill, Words::Shield);

/// The pieces of the stamina line: the row, the fill of its meter and its word.
const STAMINA: (Piece, Piece, Words) = (Piece::StaminaRow, Piece::StaminaFill, Words::Stamina);

pub(super) use write::plugin;
#[cfg(test)]
pub(super) use write::shows;

/// A node of the corner that follows the state of the robot.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Piece {
    /// The whole corner, faded out while the body is whole, rested and the shield full.
    Root,
    /// The figure, shown while a part is hurt or the shield drained.
    Figure,
    /// The fill of one body part, as high as its health.
    Part(Part),
    /// The shield line, gone without a shield or with a whole body behind a full one.
    ShieldRow,
    /// The fill of the shield meter, as wide as its charge.
    ShieldFill,
    /// The stamina line, gone while stamina is whole.
    StaminaRow,
    /// The fill of the stamina meter, as wide as what is left.
    StaminaFill,
    /// The line that names the worst part, gone while every part is over half.
    WorstRow,
    /// The danger icon of that line, gone while the worst part is over a quarter.
    Alarm,
    /// The armor line, gone without armor or with a whole body behind a full shield.
    Armor,
}

/// A text of the corner that follows the state of the robot.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Words {
    /// The worst part and its health.
    Worst,
    /// The state of the shield after its meter.
    Shield,
    /// "Winded" after the stamina meter.
    Stamina,
    /// The share of a blow the armor stops.
    Armor,
}

/// A HUD line marked `piece`, hidden until it has something to say.
fn line(piece: Piece) -> impl Bundle {
    (
        piece,
        Node {
            display: Display::None,
            align_items: AlignItems::Center,
            column_gap: px(theme::ICON_GAP),
            min_height: px(theme::LINE_SMALL),
            ..default()
        },
    )
}

/// A text of the corner marked `words`, 16 pixels in `TEXT`, that starts as `content`.
fn words(words: Words, content: &str) -> impl Bundle {
    (
        words,
        text(content, Role::Small, theme::TEXT),
        TextLayout::no_wrap(),
    )
}

/// A meter line named `label`: its name, a meter whose fill is `fill_piece`, and its state in a
/// word in `state`.
fn meter(label: &'static str, (row, fill_piece, state): (Piece, Piece, Words)) -> impl Bundle {
    let fill = Node {
        width: percent(0),
        height: percent(100),
        ..default()
    };
    let track = (
        Node {
            width: px(SHIELD_METER),
            height: px(METER),
            flex_shrink: 0.0,
            ..default()
        },
        BackgroundColor(theme::HAIRLINE),
        children![(fill_piece, fill, BackgroundColor(theme::TEXT))],
    );
    (
        line(row),
        children![
            (text(label, Role::Small, theme::TEXT), TextLayout::no_wrap()),
            track,
            words(state, ""),
        ],
    )
}

/// The robot condition corner: the figure, then the worst part, the shield, the stamina and the
/// armor.
pub(super) fn widget() -> impl Bundle {
    let alarm = (
        Piece::Alarm,
        icon_sized(Icon::Danger, Tone::Plain, theme::ICON_SMALL),
    );
    let worst = (
        line(Piece::WorstRow),
        children![alarm, words(Words::Worst, "")],
    );
    let armor = (line(Piece::Armor), children![words(Words::Armor, "")]);
    (
        Piece::Root,
        (gate(Element::Integrity), Quiet(true)),
        Node {
            display: Display::None,
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::FlexStart,
            row_gap: px(theme::S1),
            ..default()
        },
        children![
            (Piece::Figure, figure::figure()),
            worst,
            meter("Shield", SHIELD),
            meter("Stamina", STAMINA),
            armor
        ],
    )
}
