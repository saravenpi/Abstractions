//! Buttons: pills that do one thing. Use [`button`] where the keyboard walks from one control
//! to the next, [`key_button`] in a bar of actions that each have their own key, and
//! [`icon_button`] where there is only room for a picture. The [`Skin`] says how much a button
//! stands out: one `Primary` a group, `Glass` for the rest, `Ghost` for quiet repeats, `Danger`
//! for what destroys something.
//!
//! ```text
//! (  [i] Label  )        (  [i] Label   Key  )        ( i )
//! button                 key_button                   icon_button, with a tooltip
//! ```

use bevy::input_focus::tab_navigation::TabIndex;
use bevy::picking::hover::Hovered;
use bevy::prelude::*;
use bevy::ui_widgets::Button;

use super::shape::{CONTROL, CONTROL_LARGE, Radius, round};
use super::skin::{Face, Ink, Skin, ink};
use crate::ui::icon::{ICON_FONT, Icon};
use crate::ui::key_line::{KeyLine, key_text};
use crate::ui::keys::{KEY_GAP, KeyName};
use crate::ui::theme;
use crate::ui::tooltip::Tip;

/// The picture of a button, coloured with it.
fn glyph(symbol: Icon, skin: Skin) -> impl Bundle {
    let node = Node {
        min_width: px(theme::ICON),
        flex_shrink: 0.0,
        ..default()
    };
    (
        Text::new(symbol.glyph()),
        TextFont::from_font_size(theme::ICON).with_font(ICON_FONT),
        TextLayout::no_wrap(),
        TextColor(ink(skin, Face::default(), Ink::Label)),
        Ink::Label,
        node,
    )
}

/// The label of a button, on one line, coloured with it.
fn words(content: &str, size: f32, skin: Skin) -> impl Bundle {
    (
        Text::new(content),
        TextFont::from_font_size(size),
        TextLayout::no_wrap(),
        TextColor(ink(skin, Face::default(), Ink::Label)),
        Ink::Label,
    )
}

/// The picture, when there is one, then the label.
fn face(symbol: Option<Icon>, content: &str, size: f32, skin: Skin) -> impl Bundle {
    let node = Node {
        align_items: AlignItems::Center,
        column_gap: px(theme::ICON_GAP),
        ..default()
    };
    let content = content.to_string();
    let parts = SpawnWith(move |parent: &mut ChildSpawner| {
        if let Some(symbol) = symbol {
            parent.spawn(glyph(symbol, skin));
        }
        parent.spawn(words(&content, size, skin));
    });
    (node, Children::spawn(parts))
}

/// What every pill carries: the widget, its hover state, its skin and its shape, `height` high.
fn pill(skin: Skin, height: f32) -> impl Bundle {
    let node = Node {
        height: px(height),
        flex_shrink: 0.0,
        align_items: AlignItems::Center,
        justify_content: JustifyContent::Center,
        column_gap: px(KEY_GAP),
        padding: UiRect::horizontal(px(theme::S3)),
        border_radius: round(Radius::Pill),
        ..default()
    };
    let face = Face::default();
    let fill = BackgroundColor(super::skin::fill(skin, face));
    (Button, Hovered::default(), skin, face, fill, node)
}

/// A button the keyboard can reach: a pill with a picture and a label, in the tab order of
/// `group`. Use it for the actions of a form, a dialog or a card.
pub fn button(
    group: i32,
    symbol: impl Into<Option<Icon>>,
    content: &str,
    skin: Skin,
) -> impl Bundle {
    let label = face(symbol.into(), content, theme::FONT_SMALL, skin);
    (pill(skin, CONTROL), TabIndex(group), children![label])
}

/// The one main action of a screen: a larger pill in body text. Use one a screen at most.
pub fn button_large(
    group: i32,
    symbol: impl Into<Option<Icon>>,
    content: &str,
    skin: Skin,
) -> impl Bundle {
    let label = face(symbol.into(), content, theme::FONT_BODY, skin);
    (pill(skin, CONTROL_LARGE), TabIndex(group), children![label])
}

/// A pointer button that shows the key doing the same thing. It takes no keyboard focus: the
/// key is its keyboard access. Use it in the bar of actions of a list or a page.
pub fn key_button(
    symbol: impl Into<Option<Icon>>,
    content: &str,
    key: impl Into<KeyLine>,
    skin: Skin,
) -> impl Bundle {
    let rest = ink(skin, Face::default(), Ink::Key);
    let cap = (
        KeyName,
        key_text(key, theme::FONT_SMALL, rest),
        TextLayout::no_wrap(),
        Ink::Key,
    );
    let label = face(symbol.into(), content, theme::FONT_SMALL, skin);
    (pill(skin, CONTROL), children![label, cap])
}

/// A round button with only a picture, named by its tooltip `tip`. Use it where a label has no
/// room: closing, clearing a field, stepping a value.
pub fn icon_button(symbol: Icon, tip: &'static str, skin: Skin) -> impl Bundle {
    let node = Node {
        width: px(CONTROL),
        height: px(CONTROL),
        flex_shrink: 0.0,
        align_items: AlignItems::Center,
        justify_content: JustifyContent::Center,
        border_radius: round(Radius::Pill),
        ..default()
    };
    let face = Face::default();
    let fill = BackgroundColor(super::skin::fill(skin, face));
    let pill = (Button, Hovered::default(), skin, face, fill, node);
    (pill, Tip(tip), children![glyph(symbol, skin)])
}
