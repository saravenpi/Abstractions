//! The chat in a headless app: its key opens it, every key typed then goes into the field and
//! nowhere else, Escape closes it, and Enter sends a line that shows with its answer.

use bevy::ecs::system::RunSystemOnce;
use bevy::input::keyboard::Key;
use bevy::prelude::*;

use super::super::field::Field;
use super::super::log::Log;
use super::super::send::{NOTE, REFUSAL};
use super::rig::{Seen, app, letter, press, tap, type_in};
use crate::screens::in_control;
use crate::ui::Typing;

/// Returns the line being typed and whether the chat is open.
fn field(app: &App) -> (String, bool) {
    let open = app.world().resource::<Typing>().is_chat();
    (app.world().resource::<Field>().text.clone(), open)
}

/// Returns the words of every line of the chat, oldest first.
fn said(app: &App) -> Vec<String> {
    let log = app.world().resource::<Log>();
    log.lines.iter().map(|line| line.words.clone()).collect()
}

/// T opens the chat and takes the game's keys: the pack key and a hotbar digit only type, and the
/// game sees none of them go down, nor T. Escape closes the chat, emptied, and gives the keys
/// back.
#[test]
fn t_opens_the_chat_and_keys_only_type() {
    let mut app = app("keys");
    letter(&mut app, KeyCode::KeyT, "t");
    assert_eq!(field(&app), (String::new(), true));
    assert!(!app.world_mut().run_system_once(in_control).unwrap());
    assert!(app.world_mut().run_system_once(crate::ui::typing).unwrap());
    letter(&mut app, KeyCode::KeyE, "e");
    letter(&mut app, KeyCode::Digit1, "1");
    letter(&mut app, KeyCode::KeyT, "t");
    assert_eq!(field(&app), ("e1t".to_string(), true));
    tap(&mut app, KeyCode::Escape, Key::Escape);
    assert_eq!(field(&app), (String::new(), false));
    assert!(app.world_mut().run_system_once(in_control).unwrap());
    assert_eq!(app.world().resource::<Seen>().0, Vec::<KeyCode>::new());
    assert!(said(&app).is_empty(), "Escape sends nothing");
}

/// The key that types a slash opens the chat with the slash typed, and Backspace takes it off.
#[test]
fn a_slash_opens_the_chat_with_a_slash() {
    let mut app = app("slash");
    letter(&mut app, KeyCode::Slash, "/");
    assert_eq!(field(&app), ("/".to_string(), true));
    tap(&mut app, KeyCode::Backspace, Key::Backspace);
    assert_eq!(field(&app), (String::new(), true));
}

/// Enter sends a plain line: it shows, with the note about other players the first time only,
/// and the chat closes.
#[test]
fn a_plain_line_shows_with_the_note_once() {
    let mut app = app("plain");
    letter(&mut app, KeyCode::KeyT, "t");
    type_in(&mut app, "hello");
    tap(&mut app, KeyCode::Enter, Key::Enter);
    assert_eq!(field(&app), (String::new(), false));
    assert_eq!(said(&app), ["hello", NOTE]);
    letter(&mut app, KeyCode::KeyT, "t");
    type_in(&mut app, "again");
    tap(&mut app, KeyCode::Enter, Key::Enter);
    assert_eq!(said(&app), ["hello", NOTE, "again"]);
}

/// /help answers with the list of commands in a development build, and with the refusal in a
/// build without the commands.
#[test]
fn help_answers() {
    let mut app = app("help");
    press(
        &mut app,
        KeyCode::Slash,
        Key::Character("/".into()),
        Some("/"),
    );
    type_in(&mut app, "help");
    tap(&mut app, KeyCode::Enter, Key::Enter);
    let lines = said(&app);
    assert_eq!(lines[0], "/help");
    match cfg!(feature = "dev") {
        true => assert!(lines[1].starts_with("Commands: /arsenal"), "{lines:?}"),
        false => assert_eq!(lines[1], REFUSAL),
    }
}
