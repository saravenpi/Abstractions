//! The chat on screen: a column of [`LINES`] lines over the field, on no fill, its texts in the
//! HUD shadow as every text of the HUD. The newest line sits at the foot of the column, right
//! above the field, and a line that shows nothing takes no room.

use bevy::prelude::*;

use super::field::Field;
use super::log::{Log, alpha};
use super::tune::{LINES, WIDTH};
use crate::ui::Typing;
use crate::ui::{Role, text, theme};

/// Marks a line of the chat, by its place in the column: 0 the top, the oldest line kept.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct ChatLine(pub usize);

/// Marks the field of the chat.
#[derive(Component, Debug, Clone, Copy)]
pub struct ChatField;

/// Returns a hidden text of the chat, 16 px in `TEXT`, that wraps at the width of the column.
fn hidden() -> impl Bundle {
    (
        text("", Role::Small, theme::TEXT),
        Node {
            display: Display::None,
            max_width: px(WIDTH),
            ..default()
        },
    )
}

/// Returns the chat column: [`LINES`] hidden lines over the hidden field. It is the first row of
/// the stack at the bottom left of the HUD, so it stands above the instruments and the frame.
pub fn column() -> impl Bundle {
    let node = Node {
        flex_direction: FlexDirection::Column,
        align_items: AlignItems::FlexStart,
        width: px(WIDTH),
        ..default()
    };
    let lines = (0..LINES).map(|at| (ChatLine(at), hidden()));
    let field = (ChatField, hidden());
    (
        node,
        Pickable::IGNORE,
        Children::spawn((SpawnIter(lines), Spawn(field))),
    )
}

/// Run condition: the newest line still shows or fades.
pub(super) fn lit(log: Res<Log>, time: Res<Time>) -> bool {
    log.lit(time.elapsed_secs_f64())
}

/// The texts of the lines of the chat.
type Lines<'w, 's> = Query<
    'w,
    's,
    (
        &'static ChatLine,
        &'static mut Text,
        &'static mut TextColor,
        &'static mut Node,
    ),
    Without<ChatField>,
>;

/// Writes each line of the log on its place, the newest at the foot, at the opacity its age
/// gives, and hides the places with no line or a line that faded out.
pub(super) fn lines(log: Res<Log>, typing: Res<Typing>, time: Res<Time>, mut shown: Lines) {
    let (now, open) = (time.elapsed_secs_f64(), typing.is_chat());
    let first = LINES.saturating_sub(log.lines.len());
    for (place, mut words, mut colour, mut node) in &mut shown {
        let said = place.0.checked_sub(first).and_then(|at| log.lines.get(at));
        let seen = said.map_or(0.0, |said| alpha(said.at, now, open));
        let display = [Display::None, Display::Flex][usize::from(seen > 0.0)];
        if node.display != display {
            node.display = display;
        }
        if let Some(said) = said.filter(|said| words.0 != said.words) {
            words.0.clone_from(&said.words);
        }
        colour.set_if_neq(TextColor(
            theme::TEXT.with_alpha(theme::TEXT.alpha() * seen),
        ));
    }
}

/// Shows the field with the line being typed and a caret while the chat is open, and hides it
/// otherwise.
pub(super) fn field(
    typed: Res<Field>,
    typing: Res<Typing>,
    mut shown: Query<(&mut Text, &mut Node), With<ChatField>>,
) {
    let open = typing.is_chat();
    let display = [Display::None, Display::Flex][usize::from(open)];
    let words = format!("> {}_", typed.text);
    for (mut text, mut node) in &mut shown {
        if node.display != display {
            node.display = display;
        }
        if open && text.0 != words {
            text.0.clone_from(&words);
        }
    }
}
