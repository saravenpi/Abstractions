//! The field of the chat: the keys that open it, the keys typed into it, and the lines sent from
//! it. Every key the field takes is taken from the game too: its press is cleared, so a key of
//! play typed into a line, a digit or the pack key, does nothing else.

use bevy::input::ButtonState;
use bevy::input::keyboard::{Key, KeyboardInput};
use bevy::prelude::*;

use super::tune::CHARS;
use crate::settings::{Persistent, Settings};
use crate::ui::Typing;

/// The sign that opens the chat with itself typed: the start of a command.
pub const SLASH: &str = "/";

/// What is typed in the chat, and the lines sent and not yet answered.
#[derive(Resource, Debug, Default)]
pub struct Field {
    /// The line being typed.
    pub text: String,
    /// The lines sent, oldest first, waiting for their answer.
    pub sent: Vec<String>,
}

/// What one key does to the field.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Edit {
    /// The field stays open, with the key typed into it or a character taken off.
    Kept,
    /// The field closes, emptied.
    Close,
    /// The field closes and sends this line, trimmed; an empty line sends nothing.
    Send(String),
}

/// Applies one pressed key `key` and the text it types to the line `text`: Escape closes and
/// empties it, Enter sends it, Backspace takes off the last character, and any other key types
/// its printable characters, up to [`CHARS`]. The text is what the layout types, dead keys and
/// AltGr included.
pub fn edit(text: &mut String, (key, typed): (&Key, &str)) -> Edit {
    match key {
        Key::Escape => {
            text.clear();
            Edit::Close
        }
        Key::Enter => Edit::Send(std::mem::take(text).trim().to_string()),
        Key::Backspace => {
            text.pop();
            Edit::Kept
        }
        _ => {
            let room = CHARS.saturating_sub(text.chars().count());
            text.extend(typed.chars().filter(|c| !c.is_control()).take(room));
            Edit::Kept
        }
    }
}

/// Returns what the field starts with when `key` opens the chat: nothing after the chat key
/// `chat`, a slash after the key that types one, and no opening after any other key or a key held
/// down.
pub fn opens(key: &KeyboardInput, chat: KeyCode) -> Option<&'static str> {
    if key.repeat {
        return None;
    }
    if key.key_code == chat {
        return Some("");
    }
    (key.text.as_deref() == Some(SLASH)).then_some(SLASH)
}

/// The keys pressed this frame and the state of the keys the game reads.
type Keys<'w, 's> = (
    MessageReader<'w, 's, KeyboardInput>,
    ResMut<'w, ButtonInput<KeyCode>>,
);

/// Opens the chat on its key, types the keys pressed into it while it is open, and closes it on
/// Escape or Enter, which sends the line. Each key the chat takes, the one that opened it
/// included, is cleared from the keys the game reads this frame.
pub(super) fn keys(
    (mut typed, mut buttons): Keys,
    settings: Res<Persistent<Settings>>,
    mut typing: ResMut<Typing>,
    mut field: ResMut<Field>,
) {
    let chat = settings.controls.keys.chat;
    for key in typed.read().filter(|key| key.state == ButtonState::Pressed) {
        if !typing.is_chat() {
            if let Some(start) = opens(key, chat) {
                *typing = Typing::Chat;
                field.text = start.to_string();
                buttons.clear_just_pressed(key.key_code);
            }
            continue;
        }
        buttons.clear_just_pressed(key.key_code);
        let text = key.text.as_deref().unwrap_or_default();
        match edit(&mut field.text, (&key.logical_key, text)) {
            Edit::Kept => {}
            Edit::Close => *typing = Typing::Off,
            Edit::Send(line) => {
                field
                    .sent
                    .extend(Some(line).filter(|line| !line.is_empty()));
                *typing = Typing::Off;
            }
        }
    }
}
