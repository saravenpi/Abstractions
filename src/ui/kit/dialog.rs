//! The dialog: a question the player must answer before anything else, over a dimmed screen.
//! Use it before something that cannot be undone, such as deleting a world, and nowhere else: a
//! choice that can be undone needs no question.
//!
//! ```text
//! +--------------------------------------+
//! |  Delete this world?                  |   the question, in body text
//! |  Its 12 hours of play are lost.      |   what it costs, in small secondary text
//! |               ( Cancel ) ( Delete )  |   the focus lands on Cancel
//! +--------------------------------------+
//! ```
//!
//! Left, Right and Tab go from one answer to the other, Enter gives the one that has the focus
//! and Escape cancels. Spawn it as a root: it sends [`Answered`] and removes itself.

use bevy::input_focus::{AutoFocus, FocusCause, InputFocus};
use bevy::prelude::*;
use bevy::ui_widgets::Activate;

use super::button::button;
use super::shape::{Radius, round};
use super::skin::Skin;
use crate::ui::icon::Icon;
use crate::ui::sound::Cancels;
use crate::ui::theme;
use crate::ui::widgets::text;

/// Tab group of the answers of a dialog, above every group of a screen.
pub const DIALOG_GROUP: i32 = 1000;

/// Layer of a dialog: above every screen, under the tooltip.
const LAYER: i32 = i32::MAX - 8;

/// An open dialog, and the control that gets the focus back once it is answered.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Dialog(pub Option<Entity>);

/// One of the two answers of a dialog: true confirms.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct Answer(pub bool);

/// The player answered the dialog `dialog`, which is gone by now.
#[derive(Event, Debug, Clone, Copy, PartialEq, Eq)]
pub struct Answered {
    /// The dialog that was answered. Mark it when you spawn it to know which one it was.
    pub dialog: Entity,
    /// True for the confirming answer, false for Cancel and Escape.
    pub confirmed: bool,
}

/// The words of a dialog.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Question<'a> {
    /// The question, short.
    pub title: &'a str,
    /// What confirming costs or does.
    pub reason: &'a str,
    /// The verb of the confirming answer, such as "Delete".
    pub confirm: &'a str,
    /// Whether confirming destroys something: the answer is then a danger pill.
    pub danger: bool,
}

/// The two answers, at the right end of the card: Cancel first, with the focus.
fn answers(question: Question) -> impl Bundle {
    let node = Node {
        justify_content: JustifyContent::FlexEnd,
        column_gap: px(theme::S2),
        margin: UiRect::top(px(theme::S2)),
        ..default()
    };
    let skin = match question.danger {
        true => Skin::Danger,
        false => Skin::Primary,
    };
    let cancel = button(DIALOG_GROUP, Icon::Close, "Cancel", Skin::Glass);
    let confirm = button(DIALOG_GROUP, Icon::Check, question.confirm, skin);
    (
        node,
        children![
            (Answer(false), Cancels, AutoFocus, cancel),
            (Answer(true), confirm)
        ],
    )
}

/// A dialog asking `question`. `opener` is the control that gets the focus back.
pub fn dialog(question: Question, opener: Option<Entity>) -> impl Bundle {
    let scrim = Node {
        position_type: PositionType::Absolute,
        width: vw(100),
        height: vh(100),
        align_items: AlignItems::Center,
        justify_content: JustifyContent::Center,
        padding: UiRect::all(px(theme::EDGE)),
        ..default()
    };
    let card = Node {
        width: px(theme::span(6)),
        flex_direction: FlexDirection::Column,
        row_gap: px(theme::S2),
        padding: UiRect::all(px(theme::S4)),
        border_radius: round(Radius::Large),
        ..default()
    };
    let body = children![
        text(question.title, theme::FONT_BODY, theme::TEXT),
        text(question.reason, theme::FONT_SMALL, theme::TEXT_2),
        answers(question)
    ];
    (
        Dialog(opener),
        scrim,
        BackgroundColor(theme::SCRIM),
        GlobalZIndex(LAYER),
        children![(card, BackgroundColor(theme::PANEL), body)],
    )
}

/// Run condition: a dialog is open, so the keys of the screen under it must wait.
pub fn dialog_open(dialogs: Query<(), With<Dialog>>) -> bool {
    !dialogs.is_empty()
}

/// Closes `dialog` with the answer `confirmed`: tells the screen, gives the focus back and
/// removes the dialog.
fn close(
    dialog: (Entity, &Dialog),
    confirmed: bool,
    focus: &mut InputFocus,
    commands: &mut Commands,
) {
    match dialog.1.0 {
        Some(opener) => focus.set(opener, FocusCause::Navigated),
        None => focus.clear(),
    }
    commands.trigger(Answered {
        dialog: dialog.0,
        confirmed,
    });
    commands.entity(dialog.0).despawn();
}

/// Closes the dialog whose answer was activated.
pub(in crate::ui) fn answer(
    event: On<Activate>,
    answers: Query<&Answer>,
    parents: Query<&ChildOf>,
    dialogs: Query<(Entity, &Dialog)>,
    (mut focus, mut commands): (ResMut<InputFocus>, Commands),
) {
    let Ok(answer) = answers.get(event.entity) else {
        return;
    };
    let mut above = parents.iter_ancestors(event.entity);
    if let Some(found) = above.find_map(|entity| dialogs.get(entity).ok()) {
        close(found, answer.0, &mut focus, &mut commands);
    }
}

/// The keys of an open dialog: Escape cancels, and Left, Right, Up, Down and Tab go to the
/// other answer.
pub(in crate::ui) fn keys(
    keys: Res<ButtonInput<KeyCode>>,
    dialogs: Query<(Entity, &Dialog)>,
    answers: Query<Entity, With<Answer>>,
    (mut focus, mut commands): (ResMut<InputFocus>, Commands),
) {
    let Some(open) = dialogs.iter().next() else {
        return;
    };
    if keys.just_pressed(KeyCode::Escape) {
        close(open, false, &mut focus, &mut commands);
        return;
    }
    let moves = [
        KeyCode::ArrowLeft,
        KeyCode::ArrowRight,
        KeyCode::ArrowUp,
        KeyCode::ArrowDown,
        KeyCode::Tab,
    ];
    let other = answers.iter().find(|entity| focus.get() != Some(*entity));
    if let (true, Some(other)) = (keys.any_just_pressed(moves), other) {
        focus.set(other, FocusCause::Navigated);
    }
}
