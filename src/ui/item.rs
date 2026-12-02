//! Text buttons: menu items, links and small step buttons.

use bevy::input_focus::tab_navigation::TabIndex;
use bevy::picking::hover::Hovered;
use bevy::prelude::*;
use bevy::ui_widgets::Button;

use super::icon::{Icon, icon, icon_slot};
use super::line::{Line, line};
use super::role::Role;
use super::style::{Look, Primary, Tone};
use super::text::label;
use super::theme;

/// What every button carries: the widget, its hover state, its look and its background.
pub fn frame() -> impl Bundle {
    (
        Button,
        Hovered::default(),
        Look::default(),
        BackgroundColor(Color::NONE),
    )
}

/// The room of an icon followed by a label. Without an icon the room stays empty.
pub fn entry<S: Into<Option<Icon>>>(
    symbol: S,
    content: &str,
    role: Role,
    tone: Tone,
) -> impl Bundle + use<S> {
    (
        line(role),
        children![
            icon_slot(symbol.into(), tone),
            label(content.to_string(), role, tone)
        ],
    )
}

/// Full-width menu row that wraps `content`: a pill. `group` orders it for keyboard navigation.
///
/// A chevron shows at its right end while it is the current row.
pub fn item_with(group: i32, content: impl Bundle) -> impl Bundle {
    (
        frame(),
        TabIndex(group),
        Line(Role::Body),
        Node {
            width: percent(100),
            justify_content: JustifyContent::SpaceBetween,
            column_gap: px(theme::GAP_S),
            padding: UiRect::axes(px(theme::GAP_S), px(theme::GAP_XS)),
            border_radius: BorderRadius::all(px(theme::RADIUS_PILL)),
            overflow: Overflow::clip(),
            ..default()
        },
        children![content, icon(Icon::ChevronRight, Tone::Marker)],
    )
}

/// Full-width menu row with an icon and body text. With [`Tone::Accent`] it is the primary
/// action, filled white.
pub fn item(symbol: impl Into<Option<Icon>>, content: &str, tone: Tone) -> impl Bundle {
    (
        item_with(0, entry(symbol, content, Role::Body, tone)),
        Primary(tone == Tone::Accent),
    )
}

/// Small action that sizes to its content and takes keyboard focus. With [`Tone::Accent`] it is
/// the primary action, filled white.
pub fn link(group: i32, symbol: impl Into<Option<Icon>>, content: &str, tone: Tone) -> impl Bundle {
    (
        frame(),
        TabIndex(group),
        Primary(tone == Tone::Accent),
        Node {
            padding: UiRect::axes(px(theme::GAP_S), px(theme::GAP_XS)),
            border_radius: BorderRadius::all(px(theme::RADIUS_PILL)),
            ..default()
        },
        children![entry(symbol, content, Role::Small, tone)],
    )
}

/// Small square icon button for stepping a value, reachable by pointer only.
pub fn step_button(symbol: Icon) -> impl Bundle {
    (
        frame(),
        Node {
            width: px(theme::ICON),
            height: px(theme::ICON),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            border_radius: BorderRadius::all(px(theme::RADIUS_PILL)),
            ..default()
        },
        children![icon(symbol, Tone::Muted)],
    )
}
