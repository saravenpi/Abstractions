//! Screen furniture: headings, pointer actions with or without a key hint, strips and notices.

use bevy::prelude::*;

use super::icon::Icon;
use super::item::{entry, frame};
use super::key_line::KeyLine;
use super::keys::{KEY_GAP, key_cap};
use super::role::Role;
use super::style::{Primary, Tone};
use super::text::label;
use super::theme;
use super::widgets::caps;

/// Section name in spaced capitals, with a gap below it.
pub fn heading(content: &str) -> impl Bundle {
    (
        caps(content),
        Node {
            margin: UiRect::bottom(px(theme::S4)),
            ..default()
        },
    )
}

/// The pill of a pointer action in `tone`: the widget, the primary fill for an accent label, and
/// its shape.
fn shell(tone: Tone) -> impl Bundle {
    let node = Node {
        align_items: AlignItems::Center,
        height: px(theme::ROW_HEIGHT),
        flex_shrink: 0.0,
        column_gap: px(KEY_GAP),
        padding: UiRect::horizontal(px(theme::INSET)),
        border_radius: BorderRadius::all(px(theme::RADIUS_PILL)),
        ..default()
    };
    (frame(), Primary(tone == Tone::Accent), node)
}

/// Pointer button with an icon, a label and the key that does the same thing: a pill. With a
/// label of [`Tone::Accent`] it is the primary action, filled white. Give it a key only where
/// the player could not find the action by looking or clicking; else use [`action_no_key`].
///
/// It takes no keyboard focus: the key is its keyboard access.
pub fn action<S: Into<Option<Icon>>, K: Into<KeyLine>>(
    symbol: S,
    content: &str,
    key: K,
    tone: Tone,
) -> impl Bundle + use<S, K> {
    let words = entry(symbol, content, Role::Small, tone);
    (shell(tone), children![words, key_cap(key)])
}

/// The same pointer button as [`action`] with no key: an icon and a label in a pill, for an
/// action the button itself shows, such as closing or going back.
pub fn action_no_key<S: Into<Option<Icon>>>(
    symbol: S,
    content: &str,
    tone: Tone,
) -> impl Bundle + use<S> {
    (
        shell(tone),
        children![entry(symbol, content, Role::Small, tone)],
    )
}

/// A horizontal strip of actions or tabs that wraps on a narrow window.
pub fn strip() -> Node {
    Node {
        align_items: AlignItems::Center,
        flex_wrap: FlexWrap::Wrap,
        column_gap: px(theme::S3),
        row_gap: px(theme::S1),
        margin: UiRect::top(px(theme::S4)),
        ..default()
    }
}

/// The back action of a page: the first thing of its footer zone, on every page. `words` says
/// what Escape does there, such as "Back", "Resume" or "Cancel". It shows no key: the button
/// already says it, and Escape is the one key every screen shares.
pub fn back(words: &str) -> impl Bundle {
    action_no_key(Icon::Back, words, Tone::Plain)
}

/// One line for a short message, empty until something writes it. It keeps its height.
pub fn notice() -> impl Bundle {
    (
        label("", Role::Small, theme::TEXT),
        Node {
            min_height: px(theme::LINE_SMALL),
            margin: UiRect::left(px(theme::INSET)),
            flex_shrink: 0.0,
            ..default()
        },
    )
}
