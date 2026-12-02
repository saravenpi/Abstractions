//! The robot condition corner, at the bottom left under the instruments: a figure of the ten
//! body parts, each a faint track filled from the bottom by its health, then HUD lines that
//! name the worst part, the shield, the stamina and the armor in words. It has no box and no
//! border, and it shows nothing while the body is whole, rested and the shield full.
//!
//! ```text
//!   figure        ten tracks, filled in TEXT, WARN under half, DANGER under a quarter
//! ! Left arm 22 % the worst part, under half; the icon under a quarter
//! Shield [###--]  Recharging
//! Stamina [#----] Winded
//! Armor 82 %
//! ```

mod figure;

use bevy::prelude::*;

use super::context::Element;
use super::fade::gate;
use super::frame::{View, tone};
use crate::condition::{Condition, Part, Shield, Stamina};
use crate::craft::Pack;
use crate::ui::{Icon, METER, Role, Tone, icon_sized, text, theme};

/// Width of the shield and stamina meters, in pixels: two columns of the grid.
const SHIELD_METER: f32 = theme::span(2);

/// The pieces of the shield line: the row, the fill of its meter and its word.
const SHIELD: (Piece, Piece, Words) = (Piece::ShieldRow, Piece::ShieldFill, Words::Shield);

/// The pieces of the stamina line: the row, the fill of its meter and its word.
const STAMINA: (Piece, Piece, Words) = (Piece::StaminaRow, Piece::StaminaFill, Words::Stamina);

/// A node of the corner that follows the state of the robot.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Piece {
    /// The whole corner, gone while the body is whole and the shield full.
    Root,
    /// The fill of one body part, as high as its health.
    Part(Part),
    /// The shield line, gone without a shield.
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
    /// The armor line, gone without armor.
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
        gate(Element::Integrity),
        Node {
            display: Display::None,
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::FlexStart,
            row_gap: px(theme::S1),
            ..default()
        },
        children![
            figure::figure(),
            worst,
            meter("Shield", SHIELD),
            meter("Stamina", STAMINA),
            armor
        ],
    )
}

/// Run condition: the corner was just spawned and needs its first state.
pub(super) fn fresh(pieces: Query<(), Added<Piece>>) -> bool {
    !pieces.is_empty()
}

/// Lays `node`, the node of `piece`, out for `view`.
fn lay(view: &View, piece: Piece, node: &mut Node) {
    let flex = |on: bool| [Display::None, Display::Flex][usize::from(on)];
    match piece {
        Piece::Root => node.display = flex(view.shown()),
        Piece::Part(part) => node.height = percent(view.body.of(part).clamp(0.0, 1.0) * 100.0),
        Piece::ShieldRow => node.display = flex(view.shield.is_some()),
        Piece::ShieldFill => node.width = percent(view.shield.unwrap_or(0.0) * 100.0),
        Piece::StaminaRow => node.display = flex(view.stamina.is_some()),
        Piece::StaminaFill => node.width = percent(view.stamina.unwrap_or(0.0) * 100.0),
        Piece::WorstRow => node.display = flex(view.named()),
        Piece::Alarm => node.display = flex(view.alarm()),
        Piece::Armor => node.display = flex(view.armor.is_some()),
    }
}

/// Writes the state of the robot to the corner: what shows, the fills and the lines.
pub(super) fn update(
    (condition, shield, pack, stamina): (
        Res<Condition>,
        Option<Res<Shield>>,
        Option<Res<Pack>>,
        Option<Res<Stamina>>,
    ),
    mut pieces: Query<(&Piece, &mut Node, Option<&mut BackgroundColor>)>,
    mut lines: Query<(&Words, &mut Text)>,
) {
    let shield = shield.as_deref().copied().unwrap_or_default();
    let rested = stamina.as_deref().copied().unwrap_or_default();
    let view = View::read(&condition, shield, pack.as_deref()).with_stamina(&rested);
    for (piece, mut node, fill) in &mut pieces {
        let mut next = node.clone();
        lay(&view, *piece, &mut next);
        node.set_if_neq(next);
        if let (Piece::Part(part), Some(mut fill)) = (piece, fill) {
            fill.set_if_neq(BackgroundColor(tone(view.body.of(*part))));
        }
    }
    for (words, mut line) in &mut lines {
        let now = match words {
            Words::Worst => view.worst_line(),
            Words::Shield => view.shield_line().to_string(),
            Words::Stamina => view.stamina_line().to_string(),
            Words::Armor => view.armor_line(),
        };
        line.set_if_neq(Text(now));
    }
}
