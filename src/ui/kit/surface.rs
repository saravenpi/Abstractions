//! Glass surfaces and what stands on them: a card that holds a group of things, a stat card
//! that shows one number, a list row with one main action, and a badge.
//!
//! ```text
//! +-----------------------+   glass_card: rounded glass, padding S4, its children S3 apart.
//! |  WORLDS               |   stat_card: a name in capitals, the number large, a fact under it.
//! |  12                   |
//! |  3 played this week   |
//! +-----------------------+
//! [ [i] Name ............................. Play  Enter ]   list_row: two lines, the action and
//! [     fact                                           ]   its key show on the current row
//! ( Online )                                               badge: a small pill, one or two words
//! ```

use bevy::input_focus::tab_navigation::TabIndex;
use bevy::prelude::*;

use super::shape::{Radius, round};
use crate::ui::icon::{Icon, icon_slot};
use crate::ui::item::{frame, label};
use crate::ui::key_line::key_label;
use crate::ui::keys::{KEY_GAP, KeyName};
use crate::ui::style::{Selected, Tone};
use crate::ui::theme;
use crate::ui::widgets::{caps, text};

/// Marks a glass card.
#[derive(Component, Debug, Clone, Copy, Default)]
pub struct GlassCard;

/// A card: a rounded glass surface that holds a group of things, its children under each other.
/// Use it to set a group apart on a page; it takes no pointer and no focus. For a card the
/// player chooses, use `card`.
pub fn glass_card() -> impl Bundle {
    let node = Node {
        flex_direction: FlexDirection::Column,
        flex_shrink: 0.0,
        row_gap: px(theme::S3),
        padding: UiRect::all(px(theme::S4)),
        border_radius: round(Radius::Large),
        ..default()
    };
    (GlassCard, node, BackgroundColor(theme::GLASS))
}

/// A stat card: `name` in spaced capitals, `value` in heading text and `fact` in small secondary
/// text, on glass. Use it for the one number a player looks for, never for a row of settings.
pub fn stat_card(name: &str, value: impl Into<String>, fact: impl Into<String>) -> impl Bundle {
    let node = Node {
        min_width: px(theme::span(3)),
        flex_direction: FlexDirection::Column,
        flex_shrink: 0.0,
        row_gap: px(theme::S1),
        padding: UiRect::all(px(theme::S4)),
        border_radius: round(Radius::Large),
        ..default()
    };
    let number = (
        text(value, theme::FONT_HEADING, theme::TEXT),
        TextLayout::no_wrap(),
    );
    let under = text(fact, theme::FONT_SMALL, theme::TEXT_2);
    (
        GlassCard,
        node,
        BackgroundColor(theme::GLASS),
        children![caps(name), number, under],
    )
}

/// The two lines of a list row: `title` in body text over `fact` in small secondary text.
fn lines(title: &str, fact: &str) -> impl Bundle {
    let node = Node {
        flex_grow: 1.0,
        min_width: px(0),
        flex_direction: FlexDirection::Column,
        overflow: Overflow::clip(),
        ..default()
    };
    (
        node,
        children![
            label(title, theme::FONT_BODY, Tone::Plain),
            label(fact, theme::FONT_SMALL, Tone::Muted)
        ],
    )
}

/// What Enter or a click does on a list row, with the Enter key: shown on the current row only.
fn does_hint(does: &str) -> impl Bundle {
    let node = Node {
        align_items: AlignItems::Center,
        column_gap: px(KEY_GAP),
        flex_shrink: 0.0,
        ..default()
    };
    let key = (KeyName, key_label("Enter", theme::FONT_SMALL, Tone::Marker));
    (
        node,
        children![label(does, theme::FONT_SMALL, Tone::Marker), key],
    )
}

/// A list row in the tab order of `group`: an icon, `title` over `fact`, and at its right end
/// what Enter or a click does there, `does`, with the Enter key, shown while the row is the
/// current one. Use it for a thing the player picks from a list to do one thing with; further
/// actions on it go in a bar of `key_button`s under the list.
pub fn list_row(
    group: i32,
    symbol: impl Into<Option<Icon>>,
    (title, fact): (&str, &str),
    does: &str,
) -> impl Bundle {
    let node = Node {
        width: percent(100),
        height: px(theme::ROW_TALL),
        flex_shrink: 0.0,
        align_items: AlignItems::Center,
        column_gap: px(theme::ICON_GAP),
        padding: UiRect::horizontal(px(theme::INSET)),
        overflow: Overflow::clip(),
        border_radius: round(Radius::Medium),
        ..default()
    };
    let mark = icon_slot(symbol.into(), Tone::Plain);
    (
        frame(),
        TabIndex(group),
        Selected(false),
        node,
        children![mark, lines(title, fact), does_hint(does)],
    )
}

/// What a badge says, which picks its fill and its text colour.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BadgeTone {
    /// A plain fact: glass.
    Neutral,
    /// The one that matters: filled.
    Accent,
    /// Something to watch.
    Warn,
    /// Something wrong.
    Danger,
}

impl BadgeTone {
    /// Returns the fill and the text colour of the badge.
    pub fn colours(self) -> (Color, Color) {
        let tint = |colour: Color| colour.with_alpha(super::skin::TINT[0]);
        match self {
            BadgeTone::Neutral => (theme::GLASS_RAISED, theme::TEXT),
            BadgeTone::Accent => (theme::ACCENT, theme::INK),
            BadgeTone::Warn => (tint(theme::WARN), theme::WARN),
            BadgeTone::Danger => (tint(theme::DANGER), theme::DANGER),
        }
    }
}

/// A badge: one or two words on a small pill. Use it for the state of a thing in a list, such
/// as "Online" or "New"; it is never an action.
pub fn badge(words: &str, tone: BadgeTone) -> impl Bundle {
    let (fill, colour) = tone.colours();
    let node = Node {
        height: px(theme::LINE_SMALL),
        flex_shrink: 0.0,
        align_items: AlignItems::Center,
        padding: UiRect::horizontal(px(theme::S2)),
        border_radius: round(Radius::Pill),
        ..default()
    };
    let said = (
        text(words, theme::FONT_SMALL, colour),
        TextLayout::no_wrap(),
    );
    (node, BackgroundColor(fill), children![said])
}
