//! The bars of actions of the multiplayer menu: one while browsing and one while a form is
//! filled, each action with its icon and its label. The buttons show no key: a click finds them.
//! The form names Tab, which moves between its fields and which no click shows.

use bevy::prelude::*;

use super::Pane;
use super::act::Act;
use crate::menus::Nav;
use crate::ui::{Cancels, Icon, Tone, action_no_key, column, key_hint, strip};

/// The actions on the list and going back.
fn browse() -> impl Bundle {
    let direct = action_no_key(Icon::Link, "Direct connect", Tone::Plain);
    let back = action_no_key(Icon::Back, "Back", Tone::Muted);
    (
        Pane::List,
        strip(),
        children![
            (action_no_key(Icon::Play, "Join", Tone::Accent), Act::Join),
            (direct, Act::Direct),
            (action_no_key(Icon::Plus, "Add", Tone::Plain), Act::Add),
            (action_no_key(Icon::Pencil, "Edit", Tone::Plain), Act::Edit),
            (
                action_no_key(Icon::Trash, "Remove", Tone::Danger),
                Act::Remove
            ),
            (
                action_no_key(Icon::Reload, "Refresh", Tone::Plain),
                Act::Refresh
            ),
            (back, Nav::Back, Cancels),
        ],
    )
}

/// Applying or dropping the form.
fn form() -> impl Bundle {
    (
        Pane::Form,
        strip(),
        children![
            (
                action_no_key(Icon::Check, "Confirm", Tone::Accent),
                Act::Confirm
            ),
            (
                action_no_key(Icon::Close, "Cancel", Tone::Plain),
                Act::Cancel
            ),
            key_hint("Switch fields", "Tab"),
        ],
    )
}

/// The two bars, of which the one that fits the mode is drawn.
pub(super) fn bars() -> impl Bundle {
    (column(percent(100), 0.0), children![browse(), form()])
}
