//! The buttons of a detail panel: what can be done with the one thing selected, each a pill with
//! its picture, its name and its key when it has one. The first one that works is filled.

use bevy::prelude::*;
use bevy::ui::InteractionDisabled;

use crate::ui::icon::Icon;
use crate::ui::key_line::KeyLine;
use crate::ui::kit::button::{key_button, pointer_button};
use crate::ui::kit::skin::Skin;
use crate::ui::theme;

/// One button of the detail panel.
#[derive(Clone)]
pub struct Offer {
    /// Its picture.
    pub icon: Option<Icon>,
    /// Its name.
    pub words: &'static str,
    /// The key that does the same, if one does.
    pub key: Option<KeyLine>,
    /// False while pressing it does nothing; the panel says why in words.
    pub enabled: bool,
}

/// Returns the index of the filled button among `offers`: the first one that works.
pub fn filled_offer(offers: &[Offer]) -> Option<usize> {
    offers.iter().position(|offer| offer.enabled)
}

/// Spawns `offer` under `row` with `act`, the component its screen answers: a pill with its
/// picture, its name and its key when it has one, filled when it is `filled`, dimmed while it
/// does nothing.
pub fn spawn_offer(row: &mut ChildSpawnerCommands, offer: &Offer, act: impl Bundle, filled: bool) {
    let skin = [Skin::Glass, Skin::Primary][usize::from(filled && offer.enabled)];
    let mut spawned = match offer.key.clone() {
        Some(key) => row.spawn((act, key_button(offer.icon, offer.words, key, skin))),
        None => row.spawn((act, pointer_button(offer.icon, offer.words, skin))),
    };
    if !offer.enabled {
        spawned.insert(InteractionDisabled);
    }
}

/// The row the buttons of a detail panel wrap in.
pub fn offers_row() -> Node {
    Node {
        width: percent(100),
        flex_shrink: 0.0,
        flex_wrap: FlexWrap::Wrap,
        column_gap: px(theme::S2),
        row_gap: px(theme::S2),
        ..default()
    }
}
