//! Buttons: pills that do one thing. Use [`button`] where the keyboard walks from one control
//! to the next, [`key_button`] in a bar of actions where a key is worth showing,
//! [`pointer_button`] in the same bar where it is not, and [`icon_button`] where there is only
//! room for a picture. The [`Skin`] says how much a button
//! stands out: one `Primary` a group, `Glass` for the rest, `Ghost` for quiet repeats, `Danger`
//! for what destroys something.
//!
//! ```text
//! (  [i] Label  )        (  [i] Label   Key  )        ( i )
//! button                 key_button                   icon_button, with a tooltip
//! ```
//!
//! | State | Primary | Glass, Danger | Ghost |
//! | --- | --- | --- | --- |
//! | Rest | `PRIMARY`, ink text | `GLASS_RAISED` | no fill, dimmed label |
//! | Pointer | `ACCENT` | `SELECT` | `HOVER` |
//! | Focus | `ACCENT` | `SELECT` | `FOCUS` |
//! | Held | `PRIMARY` | `PRESSED` | `PRESSED` |
//! | Disabled | no fill, `TEXT_OFF` | no fill, `TEXT_OFF` | no fill, `TEXT_OFF` |

use bevy::input_focus::tab_navigation::TabIndex;
use bevy::prelude::*;

use super::shape::{CONTROL, CONTROL_LARGE};
use super::skin::Skin;
use crate::ui::icon::{Icon, icon};
use crate::ui::item::frame;
use crate::ui::key_line::KeyLine;
use crate::ui::keys::{KEY_GAP, key_cap};
use crate::ui::line::line;
use crate::ui::role::Role;
use crate::ui::style::Primary;
use crate::ui::text::label;
use crate::ui::theme;
use crate::ui::tooltip::Tip;

/// The picture, when there is one, then the label in text of `role`, on one line.
fn face(symbol: Option<Icon>, content: &str, role: Role, skin: Skin) -> impl Bundle {
    let content = content.to_string();
    let parts = SpawnWith(move |parent: &mut ChildSpawner| {
        if let Some(symbol) = symbol {
            parent.spawn(icon(symbol, skin.tone()));
        }
        parent.spawn(label(content, role, skin.tone()));
    });
    (line(role), Children::spawn(parts))
}

/// What every pill carries: the widget, its look, its skin and its shape, `height` high.
fn pill(skin: Skin, height: f32) -> impl Bundle {
    let node = Node {
        height: px(height),
        flex_shrink: 0.0,
        align_items: AlignItems::Center,
        justify_content: JustifyContent::Center,
        column_gap: px(KEY_GAP),
        padding: UiRect::horizontal(px(theme::S3)),
        border_radius: BorderRadius::all(px(theme::RADIUS_PILL)),
        ..default()
    };
    (frame(), skin, Primary(skin.primary()), node)
}

/// A button the keyboard can reach: a pill with a picture and a label, in the tab order of
/// `group`. Use it for the actions of a form, a dialog or a card.
pub fn button(
    group: i32,
    symbol: impl Into<Option<Icon>>,
    content: &str,
    skin: Skin,
) -> impl Bundle {
    let words = face(symbol.into(), content, Role::Small, skin);
    (pill(skin, CONTROL), TabIndex(group), children![words])
}

/// The one main action of a screen: a larger pill in body text. Use one a screen at most.
pub fn button_large(
    group: i32,
    symbol: impl Into<Option<Icon>>,
    content: &str,
    skin: Skin,
) -> impl Bundle {
    let words = face(symbol.into(), content, Role::Body, skin);
    (pill(skin, CONTROL_LARGE), TabIndex(group), children![words])
}

/// A pointer button that shows the key doing the same thing. It takes no keyboard focus: the
/// key is its keyboard access. Use it in the bar of actions of a list or a page, only for a key
/// the player could not find otherwise. `ui::action` is the same button without a skin, for the
/// screens written before the kit.
pub fn key_button(
    symbol: impl Into<Option<Icon>>,
    content: &str,
    key: impl Into<KeyLine>,
    skin: Skin,
) -> impl Bundle {
    let words = face(symbol.into(), content, Role::Small, skin);
    (pill(skin, CONTROL), children![words, key_cap(key)])
}

/// The same pointer button as [`key_button`] with no key: a picture and a label in a pill that
/// takes no keyboard focus. Use it in a bar of actions for what the button itself shows.
pub fn pointer_button(symbol: impl Into<Option<Icon>>, content: &str, skin: Skin) -> impl Bundle {
    let words = face(symbol.into(), content, Role::Small, skin);
    (pill(skin, CONTROL), children![words])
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
        border_radius: BorderRadius::all(px(theme::RADIUS_PILL)),
        ..default()
    };
    let round = (frame(), skin, Primary(skin.primary()), node);
    (round, Tip(tip), children![icon(symbol, skin.tone())])
}
