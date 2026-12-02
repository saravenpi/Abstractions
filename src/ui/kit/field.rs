//! Text fields: a box the player types in, and a search field with its icon and a button that
//! clears it. Use a text field for a name, an address or a number typed once, under a section
//! title that says what it is: a field always has a visible label. Use a search field to narrow
//! a list as the player types.
//!
//! ```text
//! [ value_                         ]     focus: brighter fill, caret after the value
//! [ what to type here              ]     empty and idle: its hint, dimmed
//! [ [s] value_                 (x) ]     search field
//! ```
//!
//! It types while it has the focus; Up, Down and Tab leave it. It sends [`Edited`] with
//! [`Value::Words`] on every change, and a finished one on Enter.

use bevy::input_focus::tab_navigation::TabIndex;
use bevy::picking::hover::Hovered;
use bevy::prelude::*;

use super::shape::CONTROL_LARGE;
use crate::ui::icon::{Icon, icon_slot};
use crate::ui::item::step_button;
use crate::ui::role::Role;
use crate::ui::style::{Filled, Look, Tone};
use crate::ui::text::text;
use crate::ui::theme;
use crate::ui::tooltip::Tip;

/// A text field: what it holds and how it takes text.
#[derive(Component, Debug, Clone, PartialEq, Eq)]
pub struct TextField {
    /// The text typed so far.
    pub value: String,
    /// What the empty field says to type, dimmed.
    pub hint: &'static str,
    /// Most characters it takes.
    pub cap: usize,
    /// Whether it hides what is typed, as a password does.
    pub secret: bool,
}

impl TextField {
    /// Returns an empty field of at most `cap` characters that says `hint` while empty.
    pub fn new(hint: &'static str, cap: usize) -> Self {
        Self {
            value: String::new(),
            hint,
            cap,
            secret: false,
        }
    }

    /// Returns the same field holding `value`.
    pub fn holding(mut self, value: impl Into<String>) -> Self {
        self.value = value.into();
        self
    }

    /// Returns the same field hiding what is typed.
    pub fn hidden(mut self) -> Self {
        self.secret = true;
        self
    }

    /// Returns what the box prints and whether it is dimmed: the value with a caret while
    /// `focused`, the hint while empty and idle. A secret value prints as stars.
    pub fn shown(&self, focused: bool) -> (String, bool) {
        let value = match self.secret {
            true => "*".repeat(self.value.chars().count()),
            false => self.value.clone(),
        };
        match (focused, value.is_empty()) {
            (true, _) => (format!("{value}_"), false),
            (false, false) => (value, false),
            (false, true) => (self.hint.to_string(), true),
        }
    }
}

/// Marks the text of a field.
#[derive(Component, Debug, Clone, Copy)]
pub struct FieldText;

/// Marks the button that empties the field it is in.
#[derive(Component, Debug, Clone, Copy)]
pub struct ClearField;

/// The box of a field: it takes the focus and the pointer but does not press like a button, and
/// rests on a faint fill that brightens while it is the current one.
fn frame(group: i32) -> impl Bundle {
    let node = Node {
        width: percent(100),
        height: px(CONTROL_LARGE),
        flex_shrink: 0.0,
        align_items: AlignItems::Center,
        column_gap: px(theme::ICON_GAP),
        padding: UiRect::horizontal(px(theme::INSET)),
        overflow: Overflow::clip(),
        border_radius: BorderRadius::all(px(theme::RADIUS_S)),
        ..default()
    };
    (
        Look::default(),
        Filled,
        Hovered::default(),
        BackgroundColor(Color::NONE),
        TabIndex(group),
        node,
    )
}

/// The text of `field` as it shows idle, which takes the room left in its box.
fn words(field: &TextField) -> impl Bundle + use<> {
    let (shown, dim) = field.shown(false);
    let colour = [theme::TEXT, theme::TEXT_2][usize::from(dim)];
    let node = Node {
        flex_grow: 1.0,
        min_width: px(0),
        ..default()
    };
    (
        FieldText,
        text(shown, Role::Body, colour),
        TextLayout::no_wrap(),
        node,
    )
}

/// A text field in the tab order of `group`, as wide as its holder.
pub fn text_field(group: i32, field: TextField) -> impl Bundle {
    let shown = words(&field);
    (field, frame(group), children![shown])
}

/// A search field in the tab order of `group`: the search icon, the text, and a round button
/// that empties it.
pub fn search_field(group: i32, field: TextField) -> impl Bundle {
    let shown = words(&field);
    let clear = (step_button(Icon::Close), ClearField, Tip("Clear"));
    let lens = icon_slot(Some(Icon::Search), Tone::Muted);
    (field, frame(group), children![lens, shown, clear])
}
