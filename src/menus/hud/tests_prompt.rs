//! Tests of the prompt line: the priority order, the course words and the one row.

use bevy::prelude::{KeyCode, MouseButton};

use super::course::{CANCEL, Course, words};
use super::prompt::{Cue, State, beside, choose, offered};
use crate::computer::{Block, Keys, RouteStatus};
use crate::player::{Interact, Offer, Verb};
use crate::settings::{KeyLabels, Keymap, Layout};

/// A state with every field set, to take away one at a time.
fn full() -> State {
    State {
        block: Some("Take off first.".to_string()),
        running: Some((KeyCode::KeyG, "Warping to Mars".to_string())),
        ready: Some((KeyCode::KeyG, "Go to Mars".to_string())),
        act: Some((Cue::Mouse(MouseButton::Right), "Open chest".to_string())),
        also: Some((Cue::Mouse(MouseButton::Left), "Break".to_string())),
        note: Some("No rounds for this gun".to_string()),
    }
}

/// A block beats a running course, which beats a course ready, which beats the action of a key; with
/// nothing, there is no row. What was just picked up is a toast, not a row. The second hint shows
/// only beside the action of a key.
#[test]
fn the_priority_order_holds() {
    let mut state = full();
    assert_eq!(choose(&state), Some((None, "Take off first.".to_string())));
    state.block = None;
    assert_eq!(
        choose(&state),
        Some((Some(Cue::Key(KeyCode::KeyG)), "Warping to Mars".to_string()))
    );
    state.running = None;
    assert_eq!(
        choose(&state),
        Some((Some(Cue::Key(KeyCode::KeyG)), "Go to Mars".to_string()))
    );
    assert_eq!(beside(&state), None);
    state.ready = None;
    assert_eq!(
        choose(&state),
        Some((
            Some(Cue::Mouse(MouseButton::Right)),
            "Open chest".to_string()
        ))
    );
    let left = Cue::Mouse(MouseButton::Left);
    assert_eq!(beside(&state), Some((left, "Break".to_string())));
    state.act = None;
    let note = Some((None, "No rounds for this gun".to_string()));
    assert_eq!((choose(&state), beside(&state)), (note, None));
    state.note = None;
    assert_eq!((choose(&state), beside(&state)), (None, None));
}

/// The course words: ready, running, blocked, and on foot a sentence that says how to board.
#[test]
fn the_course_words_follow_the_route() {
    let course = |route| Course {
        name: "Mars".to_string(),
        route,
        gap: None,
    };
    let key = &Keys {
        board: "F".to_string(),
        rise: "Space".to_string(),
        go: "G".to_string(),
    };
    let ready = words(&course(RouteStatus::Idle), true, key);
    assert_eq!(ready.ready.as_deref(), Some("Go to Mars"));
    let warp = words(&course(RouteStatus::InWarp), true, key);
    assert_eq!(warp.running.as_deref(), Some(CANCEL));
    let spool = words(&course(RouteStatus::Spooling), true, key);
    assert_eq!(spool.running.as_deref(), Some(CANCEL));
    let stuck = words(&course(RouteStatus::Blocked(Block::Landed)), true, key);
    assert!(stuck.block.is_some() && stuck.running.is_none());
    let walking = words(&course(RouteStatus::Idle), false, key);
    assert_eq!(
        walking.block.as_deref(),
        Some("Board your ship first: walk to the hatch and press F.")
    );
}

/// Every action names itself and what it acts on, with what does it: on foot the right mouse
/// button for those the interact key shares, the door and the repair station of the home base in
/// the words they offer, the left mouse button held for stone; leaving the ship keeps the board
/// key and a patch the mend key, as they are bound.
#[test]
fn every_offered_action_names_its_key_and_its_thing() {
    let mut keys = Keymap::default();
    keys.ship.board = KeyCode::KeyT;
    keys.mend = KeyCode::KeyY;
    let said = |verb, thing| {
        let mut interact = Interact::default();
        interact.offer(verb, thing);
        interact.settle();
        offered(interact.chosen().expect("one offer"), &keys)
    };
    let row = |cue: Cue, words: &str| (cue, words.to_string());
    let right = Cue::Mouse(MouseButton::Right);
    for (verb, thing, words) in [
        (Verb::Carve, "thigh", "Cut the thigh"),
        (Verb::Pull, "flint javelin", "Pull out the flint javelin"),
        (Verb::Take, "flint javelin", "Take the flint javelin"),
    ] {
        assert_eq!(said(verb, thing), row(right, words));
    }
    for (verb, thing) in [(Verb::Door, "Close door"), (Verb::Repair, "Repair")] {
        assert_eq!(said(verb, thing), row(right, thing));
    }
    assert_eq!(said(Verb::Board, ""), row(right, "Board"));
    let (leave, left) = (Cue::Key(KeyCode::KeyT), Cue::Mouse(MouseButton::Left));
    assert_eq!(said(Verb::Leave, ""), row(leave, "Leave the ship"));
    assert_eq!(said(Verb::Stone, ""), row(left, "Break off stone"));
    assert_eq!(
        said(Verb::Mend, "Left arm"),
        row(Cue::Key(KeyCode::KeyY), "Mend the left arm")
    );
}

/// A take names what it takes and its mass, in kilograms or in grams, on the right mouse button.
#[test]
fn a_take_names_the_thing_and_its_mass() {
    let mut keys = Keymap::default();
    keys.ship.board = KeyCode::KeyT;
    let flint = Offer {
        verb: Verb::Take,
        thing: "flint",
        grams: Some(1_200),
        down: None,
    };
    let said = |offer| offered(offer, &keys).1;
    assert_eq!(offered(flint, &keys).0, Cue::Mouse(MouseButton::Right));
    assert_eq!(said(flint), "Take the flint 1.2 kg");
    let light = Offer {
        grams: Some(300),
        ..flint
    };
    assert_eq!(said(light), "Take the flint 300 g");
    let unweighed = Offer {
        grams: None,
        ..flint
    };
    assert_eq!(said(unweighed), "Take the flint");
}

/// On foot a course set to fly gives the line to an action a key can do now, and keeps it with
/// nothing to do; in the ship it keeps the line.
#[test]
fn an_action_on_foot_beats_the_course() {
    let board = Some("Board the ship to fly: press E.".to_string());
    assert_eq!(super::course::yielded(board.clone(), false, true), None);
    assert_eq!(super::course::yielded(board.clone(), false, false), board);
    assert_eq!(super::course::yielded(board.clone(), true, true), board);
}

/// A cut names the part and what it gives on the right mouse button, and breaking stone names
/// the left one.
#[test]
fn a_cut_and_a_stone_name_themselves() {
    let mut keys = Keymap::default();
    keys.ship.board = KeyCode::KeyF;
    let cut = Offer {
        verb: Verb::Carve,
        thing: "thigh",
        grams: Some(4_200),
        down: None,
    };
    assert_eq!(
        offered(cut, &keys),
        (
            Cue::Mouse(MouseButton::Right),
            "Cut the thigh 4.2 kg".to_string()
        )
    );
    let stone = Offer {
        verb: Verb::Stone,
        thing: "",
        grams: None,
        down: None,
    };
    assert_eq!(
        offered(stone, &keys),
        (Cue::Mouse(MouseButton::Left), "Break off stone".to_string())
    );
}

/// The cap of the prompt names the key as the layout prints it: the key of walking forward is
/// W on QWERTY and Z on AZERTY, and a key that prints nothing keeps its name. The sentences of
/// the course name their keys the same way, each marked to show in a keycap.
#[test]
fn the_cap_names_the_key_as_the_layout_prints_it() {
    let (keys, french) = (Keymap::default(), KeyLabels::of(Layout::Azerty));
    assert_eq!(KeyLabels::default().label(keys.forward), "W");
    assert_eq!(french.label(keys.forward), "Z");
    assert_eq!(french.label(keys.map), ",");
    assert_eq!(french.label(keys.jump), "Space");
    let mut learned = KeyLabels::default();
    let typed = bevy::input::keyboard::Key::Character("a".into());
    learned.learn(keys.ship.turn_left, &typed);
    assert_eq!(learned.label(keys.ship.turn_left), "A");
    assert_eq!(Keys::of(&keys, &learned).board, crate::ui::mark("F"));
    assert_eq!(Keys::of(&keys, &french).go, crate::ui::mark("G"));
    let stuck = Block::Landed.words(&Keys::of(&keys, &french));
    assert_eq!(stuck, "Take off first: hold \u{27E6}Space\u{27E7}.");
}
