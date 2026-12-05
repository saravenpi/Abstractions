//! The chat, as in Minecraft: the chat key, T by default, opens a one-line field at the bottom
//! left of the HUD, above the instruments and the frame of the robot, and the key that types a
//! slash opens it with the slash typed. Enter sends the line and Escape closes the field. While
//! it is open every key types into it and the keys of the game stand down: the chat is a place
//! the letters go, `ui::Typing::Chat`, so `ui::typing` holds and `screens::in_control` is false.
//!
//! The last lines show above the field for a few seconds and fade; all of them show while it is
//! open. A plain line shows here only, with a note that talking to other players comes later. A
//! line that starts with a slash is a command: in a development build the registry of
//! `commands` runs it, in a release build no command is compiled in and the chat says so.

#[cfg(feature = "dev")]
mod commands;
mod field;
mod log;
mod send;
#[cfg(test)]
mod tests;
mod tune;
mod view;

pub(super) use view::column;

use bevy::input::InputSystems;
use bevy::prelude::*;

use crate::menus::Menu;
use crate::screens::{Screen, in_control};
use crate::ui::Typing;

/// Run condition: the letters typed go into the chat.
fn chatting(typing: Option<Res<Typing>>) -> bool {
    typing.is_some_and(|typing| typing.is_chat())
}

/// Returns whether the HUD shows: while the player controls the game, `control`, and while the
/// chat over the game is open.
pub(super) fn up(In(control): In<bool>, typing: Option<Res<Typing>>) -> bool {
    control || chatting(typing)
}

/// Closes the chat and empties its field, so it never stays open behind a menu or into the next
/// world.
fn close(mut typing: ResMut<Typing>, mut field: ResMut<field::Field>) {
    if typing.is_chat() {
        *typing = Typing::Off;
    }
    if !field.text.is_empty() {
        field.text.clear();
    }
}

/// Registers the chat: its keys right after the input is read, so the game never sees a key typed
/// into it, then the answers to the lines sent and the drawing of the lines and the field.
pub(super) fn plugin(app: &mut App) {
    let typed = || resource_changed::<Typing>;
    let open = chatting.or_else(typed());
    app.init_resource::<Typing>()
        .init_resource::<field::Field>()
        .init_resource::<log::Log>()
        .add_systems(OnExit(Menu::None), close)
        .add_systems(OnExit(Screen::Gameplay), close)
        .add_systems(
            PreUpdate,
            field::keys
                .after(InputSystems)
                .run_if(in_control.or_else(chatting)),
        )
        .add_systems(
            Update,
            (
                send::send.run_if(send::waiting),
                view::lines.run_if(view::lit.or_else(open)),
                view::field.run_if(resource_changed::<field::Field>.or_else(typed())),
            )
                .chain()
                .run_if(in_state(Screen::Gameplay)),
        );
}
