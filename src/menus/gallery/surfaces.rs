//! The surfaces and the feedback of the gallery: rows, cards, bars, badges, key hints, a
//! tooltip and an empty state.

use bevy::prelude::*;
use bevy::ui::InteractionDisabled;

use super::strip;
use crate::ui::{
    BadgeTone, Icon, Skin, badge, busy, column, empty_state, glass_card, icon_button, key_hint,
    list_row, progress, rows, section, stat_card, text, theme,
};

/// The badges, one of each tone.
fn badges() -> impl Bundle {
    let all = children![
        badge("Neutral", BadgeTone::Neutral),
        badge("Accent", BadgeTone::Accent),
        badge("Warning", BadgeTone::Warn),
        badge("Danger", BadgeTone::Danger),
    ];
    (strip(), all)
}

/// The list rows, the last one disabled.
fn list() -> impl Bundle {
    let newer = ("A disabled row", "Made by a newer version");
    let off = (
        list_row(0, Icon::Planet, newer, "Play"),
        InteractionDisabled,
    );
    let all = children![
        list_row(0, Icon::Planet, ("Aster", "Played 2 hours ago"), "Play"),
        list_row(0, Icon::Planet, ("Brume", "Played last week"), "Play"),
        off,
    ];
    (rows(), all)
}

/// The surfaces: list rows with one action, three figures and a card.
pub(super) fn surfaces() -> impl Bundle {
    let figures = children![
        stat_card("Worlds", "12", "3 this week"),
        stat_card("Played", "41 h", "Since the first world"),
        stat_card("Planets seen", "7", "Of 64"),
    ];
    let words = "A card sets a group of a panel apart.";
    let card = (
        glass_card(),
        children![text(words, theme::FONT_SMALL, theme::TEXT_2)],
    );
    let all = children![list(), (strip(), figures), card];
    let body = (column(percent(100), theme::S3), all);
    section(Icon::Planet, "Surfaces", body)
}

/// The feedback: progress empty, half and full, the busy bar, badges, a key hint, a button
/// named by its tooltip and an empty state.
pub(super) fn feedback() -> impl Bundle {
    let tipped = icon_button(Icon::Close, "Hover me: this is a tooltip", Skin::Glass);
    let hinted = children![key_hint("Open the map", "M"), tipped];
    let why = "An empty state says why in words, under its picture.";
    let all = children![
        progress(0.0),
        progress(0.5),
        progress(1.0),
        busy(),
        badges(),
        (strip(), hinted),
        empty_state(Icon::Planet, "No world yet", why),
    ];
    let body = (column(percent(100), theme::S3), all);
    section(Icon::Info, "Feedback", body)
}
