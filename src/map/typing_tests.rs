//! Tests of typing on the map: while the search is typed, every key of the map, a digit or a
//! letter, goes into the search and nothing else moves.

use bevy::prelude::*;

use crate::computer::tests_rig::{game, run, tap};
use crate::computer::{Board, Computer, Destination, Lens, Typing};
use crate::map::level::Level;
use crate::map::{Desk, Pick, Places, Scope};

/// Each key of the map with the text it types, Backspace aside. Each would change the level,
/// the selection, the view, the pins, the course or the screen if the map took it.
const BOUND: [(KeyCode, Option<&str>); 22] = [
    (KeyCode::Digit0, Some("0")),
    (KeyCode::ArrowLeft, None),
    (KeyCode::ArrowRight, None),
    (KeyCode::ArrowUp, None),
    (KeyCode::ArrowDown, None),
    (KeyCode::KeyG, Some("g")),
    (KeyCode::KeyH, Some("h")),
    (KeyCode::KeyP, Some("p")),
    (KeyCode::KeyR, Some("r")),
    (KeyCode::Delete, None),
    (KeyCode::KeyW, Some("w")),
    (KeyCode::KeyA, Some("a")),
    (KeyCode::KeyS, Some("s")),
    (KeyCode::KeyD, Some("d")),
    (KeyCode::Equal, Some("=")),
    (KeyCode::Minus, Some("-")),
    (KeyCode::PageUp, None),
    (KeyCode::PageDown, None),
    (KeyCode::Tab, Some("\t")),
    (KeyCode::KeyM, Some("m")),
    (KeyCode::KeyB, Some("b")),
    (KeyCode::Slash, Some("/")),
];

/// What a key of the map would change: the screen, the level, the selection, the view, the
/// pins and the course.
type Held = (Computer, Level, Pick, Lens, Places, Destination);

/// Returns what a key of the map would change.
fn held(app: &App) -> Held {
    let world = app.world();
    (
        *world.resource::<State<Computer>>().get(),
        *world.resource::<Level>(),
        world.resource::<Desk>().pick,
        world.resource::<Scope>().lens,
        world.resource::<Places>().clone(),
        *world.resource::<Destination>(),
    )
}

/// With the search typed, the digits of the levels, the arrows, the keys of the actions, the
/// pan, zoom, whole and page keys, the board computer key, the map key and the pin key only
/// type into the search, and Backspace takes a character off it instead of going back. The
/// screen stays open on the same level, selection, view, pins and course.
#[test]
fn typing_takes_every_key_of_the_map() {
    let mut app = game("map-typing");
    tap(&mut app, KeyCode::Tab, None);
    run(&mut app, 5);
    tap(&mut app, KeyCode::Slash, None);
    let before = held(&app);
    for (code, text) in [(KeyCode::Digit1, "1"), (KeyCode::Digit2, "2")] {
        tap(&mut app, code, Some(text));
    }
    tap(&mut app, KeyCode::Backspace, None);
    for (code, text) in BOUND {
        tap(&mut app, code, text);
        assert_eq!(before, held(&app), "{code:?} acted on the map");
    }
    run(&mut app, 3);
    assert_eq!(before, held(&app));
    assert_eq!(*app.world().resource::<Typing>(), Typing::Search);
    assert_eq!(app.world().resource::<Board>().filter, "10ghprwasd=-mb/");
}

/// Escape leaves the search and keeps the map open; the map keys work again after it: a digit
/// changes the level.
#[test]
fn escape_leaves_the_search_and_the_keys_come_back() {
    let mut app = game("map-typing-escape");
    tap(&mut app, KeyCode::Tab, None);
    run(&mut app, 5);
    tap(&mut app, KeyCode::Slash, None);
    tap(&mut app, KeyCode::Digit1, Some("1"));
    tap(&mut app, KeyCode::Escape, None);
    run(&mut app, 2);
    assert_eq!(
        *app.world().resource::<State<Computer>>().get(),
        Computer::Open
    );
    assert!(app.world().resource::<Typing>().is_off());
    assert_eq!(*app.world().resource::<Level>(), Level::Chart);
    tap(&mut app, KeyCode::Digit1, Some("1"));
    run(&mut app, 3);
    assert!(matches!(*app.world().resource::<Level>(), Level::Planet(_)));
}
