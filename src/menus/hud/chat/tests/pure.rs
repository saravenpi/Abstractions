//! The pure rules of the chat: what a key does to the field, which keys open it, how long a line
//! shows, how many lines are kept, and which build refuses commands.

use bevy::input::ButtonState;
use bevy::input::keyboard::{Key, KeyboardInput};
use bevy::prelude::*;

use super::super::field::{Edit, SLASH, edit, opens};
use super::super::log::{Log, alpha};
use super::super::send::{REFUSAL, refused};
use super::super::tune::{CHARS, FADE, LINES, SHOW};

/// Returns a press of `code` that types `text`.
fn pressed(code: KeyCode, text: Option<&str>) -> KeyboardInput {
    KeyboardInput {
        key_code: code,
        logical_key: Key::Character(text.unwrap_or_default().into()),
        state: ButtonState::Pressed,
        text: text.map(Into::into),
        repeat: false,
        window: Entity::PLACEHOLDER,
    }
}

/// Printable characters type, control characters and the cap do not, Backspace takes one off,
/// Escape empties and closes, and Enter sends the line trimmed.
#[test]
fn keys_edit_the_line() {
    let mut text = String::new();
    let letter = Key::Character("a".into());
    assert_eq!(edit(&mut text, (&letter, "é1 ")), Edit::Kept);
    assert_eq!(edit(&mut text, (&letter, "\t")), Edit::Kept);
    assert_eq!(text, "é1 ");
    assert_eq!(edit(&mut text, (&Key::Backspace, "")), Edit::Kept);
    assert_eq!(
        edit(&mut text, (&Key::Enter, "")),
        Edit::Send("é1".to_string())
    );
    assert!(text.is_empty());
    edit(&mut text, (&letter, &"x".repeat(CHARS + 5)));
    assert_eq!(text.chars().count(), CHARS);
    assert_eq!(edit(&mut text, (&Key::Escape, "")), Edit::Close);
    assert!(text.is_empty());
}

/// The chat key opens an empty field, the key that types a slash opens it with the slash, and a
/// held key or any other key opens nothing.
#[test]
fn the_chat_key_and_the_slash_open_the_chat() {
    let chat = KeyCode::KeyT;
    assert_eq!(opens(&pressed(chat, Some("t")), chat), Some(""));
    assert_eq!(
        opens(&pressed(KeyCode::Period, Some(SLASH)), chat),
        Some(SLASH)
    );
    assert_eq!(opens(&pressed(KeyCode::KeyE, Some("e")), chat), None);
    let held = KeyboardInput {
        repeat: true,
        ..pressed(chat, Some("t"))
    };
    assert_eq!(opens(&held, chat), None);
}

/// A line shows whole for its seconds, fades, then is gone; an open chat shows every line whole.
/// The chat keeps its last lines only.
#[test]
fn lines_fade_and_the_log_keeps_the_last() {
    assert_eq!(alpha(10.0, 10.0 + SHOW, false), 1.0);
    let half = alpha(10.0, 10.0 + SHOW + FADE * 0.5, false);
    assert!((half - 0.5).abs() < 1e-4, "{half}");
    assert_eq!(alpha(10.0, 10.0 + SHOW + FADE, false), 0.0);
    assert_eq!(alpha(10.0, 1000.0, true), 1.0);
    let mut log = Log::default();
    for at in 0..LINES + 3 {
        log.say(format!("line {at}"), at as f64);
    }
    assert_eq!(log.lines.len(), LINES);
    assert_eq!(log.lines[0].words, "line 3");
    assert!(log.lit((LINES + 2) as f64 + SHOW) && !log.lit(1000.0));
}

/// A build without the developer commands refuses every command; a development build refuses
/// none.
#[test]
fn a_release_build_refuses_commands() {
    assert_eq!(refused(false), Some(REFUSAL));
    assert_eq!(REFUSAL, "Commands are for development builds.");
    assert_eq!(refused(true), None);
}
