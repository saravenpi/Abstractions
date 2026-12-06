//! The robot condition corner, at the bottom left under the instruments: a small figure of the
//! ten body parts, each a faint track filled from the bottom by its health, and beside it the
//! health of the whole robot as a number and a bar, what each hurt part costs in words, then the
//! shield, the stamina and the armor. It has no box and no border, and it shows nothing while
//! the body is whole, rested and the shield full. Spent stamina alone shows its meter alone, and
//! the corner fades in and out.
//!
//! ```text
//!        ! Health 18% Critical     the number in TEXT, WARN under half, DANGER under a quarter
//! figure [=====---------------]    the bar of the health, in the same tone
//!        Left leg 20%: slower      up to three hurt parts, worst first, and what each costs
//!        [###-----] Shield Recharging
//!        [#-------] Stamina Winded
//!        Armour 82%
//! ```

mod figure;
mod mend;
mod read;
mod write;

use bevy::ecs::spawn::SpawnIter;
use bevy::prelude::*;

use super::context::Element;
use super::fade::{Quiet, gate};
use crate::condition::Part;
use crate::ui::{Icon, METER, Role, Tone, icon_sized, text, theme};

use read::COSTS;
pub(super) use write::plugin;
#[cfg(test)]
pub(super) use write::shows;

/// Width of the health bar, in pixels: three columns of the grid.
const HEALTH_BAR: f32 = theme::span(3);

/// Width of the shield and stamina meters, in pixels: two columns of the grid.
const SHIELD_METER: f32 = theme::span(2);

/// The pieces of the shield line: the row, the fill of its meter and its word.
const SHIELD: (Piece, Piece, Words) = (Piece::ShieldRow, Piece::ShieldFill, Words::Shield);

/// The pieces of the stamina line: the row, the fill of its meter and its word.
const STAMINA: (Piece, Piece, Words) = (Piece::StaminaRow, Piece::StaminaFill, Words::Stamina);

/// A node of the corner that follows the state of the robot.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Piece {
    /// The whole corner, faded out while the body is whole, rested and the shield full.
    Root,
    /// The figure, shown while a part is hurt or the shield drained.
    Figure,
    /// The fill of one body part, as high as its health.
    Part(Part),
    /// The line of the health of the robot, shown with the figure.
    HealthRow,
    /// The bar of the health, shown with the figure.
    HealthBar,
    /// The fill of the health bar, as wide as the health and in its tone.
    HealthFill,
    /// The danger icon of the health line, shown while the robot is critical.
    Alarm,
    /// The line of the hurt part of this rank, worst first, gone when fewer parts are hurt.
    Cost(usize),
    /// The shield line, gone without a shield or with a whole body behind a full one.
    ShieldRow,
    /// The fill of the shield meter, as wide as its charge.
    ShieldFill,
    /// The stamina line, gone while stamina is whole.
    StaminaRow,
    /// The fill of the stamina meter, as wide as what is left.
    StaminaFill,
    /// The armor line, gone without armor or with a whole body behind a full shield.
    Armor,
}

/// A text of the corner that follows the state of the robot.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Words {
    /// "Health 64%", in the tone of the health.
    Health,
    /// "Critical" after the health, in the danger colour.
    State,
    /// The hurt part of this rank, its health and what it costs.
    Cost(usize),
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

/// A track `width` by `height` pixels on the hairline, with a fill marked `fill_piece` that
/// starts empty.
fn track(fill_piece: Piece, width: f32, height: f32) -> impl Bundle {
    let fill = Node {
        width: percent(0),
        height: percent(100),
        ..default()
    };
    (
        Node {
            width: px(width),
            height: px(height),
            flex_shrink: 0.0,
            ..default()
        },
        BackgroundColor(theme::HAIRLINE),
        children![(fill_piece, fill, BackgroundColor(theme::TEXT))],
    )
}

/// A meter line named `label`: a thin meter whose fill is `fill_piece`, its name, and its state
/// in a word in `state`.
fn meter(label: &'static str, (row, fill_piece, state): (Piece, Piece, Words)) -> impl Bundle {
    (
        line(row),
        children![
            track(fill_piece, SHIELD_METER, METER),
            (text(label, Role::Small, theme::TEXT), TextLayout::no_wrap()),
            words(state, ""),
        ],
    )
}

/// The health line, "Health 18%  Critical", the state set apart, with the danger icon while the
/// robot is critical.
fn health_row() -> impl Bundle {
    let alarm = (
        Piece::Alarm,
        icon_sized(Icon::Danger, Tone::Plain, theme::ICON_SMALL),
    );
    let state = (
        Node {
            margin: UiRect::left(px(theme::S2)),
            ..default()
        },
        children![words(Words::State, "")],
    );
    (
        line(Piece::HealthRow),
        children![alarm, words(Words::Health, ""), state],
    )
}

/// The bar of the health under its line, twice as thick as the other meters.
fn health_bar() -> impl Bundle {
    (
        Piece::HealthBar,
        Node {
            display: Display::None,
            margin: UiRect::bottom(px(theme::S1)),
            ..default()
        },
        children![track(Piece::HealthFill, HEALTH_BAR, theme::S2)],
    )
}

/// The lines beside the figure: the health and its bar, the hurt parts, the shield, the stamina
/// and the armor.
fn lines() -> impl Bundle {
    let cost = |rank: usize| {
        (
            line(Piece::Cost(rank)),
            children![words(Words::Cost(rank), "")],
        )
    };
    let armor = (line(Piece::Armor), children![words(Words::Armor, "")]);
    (
        Node {
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::FlexStart,
            ..default()
        },
        Children::spawn((
            Spawn(health_row()),
            Spawn(health_bar()),
            SpawnIter((0..COSTS).map(cost)),
            Spawn(meter("Shield", SHIELD)),
            Spawn(meter("Stamina", STAMINA)),
            Spawn(armor),
        )),
    )
}

/// The robot condition corner: the figure, and beside it the health, the hurt parts, the shield,
/// the stamina and the armor.
pub(super) fn widget() -> impl Bundle {
    (
        Piece::Root,
        (gate(Element::Integrity), Quiet(true)),
        Node {
            display: Display::None,
            align_items: AlignItems::FlexStart,
            column_gap: px(theme::S3),
            ..default()
        },
        children![(Piece::Figure, figure::figure()), lines()],
    )
}
