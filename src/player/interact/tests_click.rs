//! Tests of the mouse buttons in context: the right one uses what the prompt names, and with
//! nothing to use it is the hand's, to place, guard, aim or draw a spear. Use beats the hand. The
//! left one held breaks what the last frame offered to break.

use bevy::prelude::*;

use super::{Interact, Interacting, SECONDARY, Secondary, Verb, hand};

/// Returns an app that settles the offers and reads the right mouse button each frame.
fn app() -> App {
    let mut app = App::new();
    app.add_plugins(Interacting)
        .init_resource::<ButtonInput<KeyCode>>()
        .init_resource::<ButtonInput<MouseButton>>();
    app
}

/// Offers `verbs` and presses the right mouse button, then runs the frame that reads both, and
/// returns what the button does until its release.
fn click(app: &mut App, verbs: &[Verb]) -> Secondary {
    let mut interact = app.world_mut().resource_mut::<Interact>();
    verbs.iter().for_each(|verb| interact.offer(*verb, "it"));
    app.world_mut()
        .resource_mut::<ButtonInput<MouseButton>>()
        .press(SECONDARY);
    app.update();
    *app.world().resource::<Secondary>()
}

/// Lets go of the right mouse button and runs a frame, which forgets what it did.
fn release(app: &mut App) {
    let mut buttons = app.world_mut().resource_mut::<ButtonInput<MouseButton>>();
    buttons.release(SECONDARY);
    app.update();
    let mut buttons = app.world_mut().resource_mut::<ButtonInput<MouseButton>>();
    buttons.clear();
    app.update();
}

/// On a door, a chest, a carcass, a spear or the ship, the right button does what the interact
/// key does, once, and the hand gets nothing of the press.
#[test]
fn the_right_button_uses_what_the_prompt_names() {
    let mut app = app();
    for verb in [
        Verb::Door,
        Verb::Open,
        Verb::Carve,
        Verb::Pull,
        Verb::Take,
        Verb::Board,
    ] {
        assert_eq!(click(&mut app, &[verb]), Secondary::Use, "{verb:?}");
        let interact = app.world().resource::<Interact>();
        let keys = app.world().resource::<ButtonInput<KeyCode>>();
        assert!(interact.pressed(verb, keys, KeyCode::KeyF), "{verb:?}");
        assert!(!hand(Some(app.world().resource::<Secondary>())));
        app.world_mut()
            .resource_mut::<ButtonInput<MouseButton>>()
            .clear();
        app.update();
        let interact = app.world().resource::<Interact>();
        let keys = app.world().resource::<ButtonInput<KeyCode>>();
        assert!(
            !interact.pressed(verb, keys, KeyCode::KeyF),
            "once: {verb:?}"
        );
        release(&mut app);
        assert_eq!(*app.world().resource::<Secondary>(), Secondary::Up);
    }
}

/// With nothing to use, or an action the button does not do (leaving the ship, breaking stone,
/// mending), the press is the hand's: it places, guards, aims or draws.
#[test]
fn with_nothing_to_use_the_right_button_is_the_hands() {
    let mut app = app();
    let none: [Verb; 0] = [];
    let alone = [[Verb::Leave], [Verb::Stone], [Verb::Mend]];
    let cases = [&none[..], &alone[0][..], &alone[1][..], &alone[2][..]];
    for verbs in cases {
        assert_eq!(click(&mut app, verbs), Secondary::Hand, "{verbs:?}");
        assert!(hand(Some(app.world().resource::<Secondary>())));
        let interact = app.world().resource::<Interact>();
        let keys = app.world().resource::<ButtonInput<KeyCode>>();
        assert!(
            verbs
                .iter()
                .all(|verb| !interact.pressed(*verb, keys, KeyCode::KeyF))
        );
        release(&mut app);
    }
}

/// What the press chose holds while the button stays down, even when the door leaves the aim.
#[test]
fn the_choice_holds_until_the_release() {
    let mut app = app();
    assert_eq!(click(&mut app, &[Verb::Door]), Secondary::Use);
    app.world_mut()
        .resource_mut::<ButtonInput<MouseButton>>()
        .clear();
    app.update();
    app.update();
    assert_eq!(*app.world().resource::<Secondary>(), Secondary::Use);
    release(&mut app);
    assert_eq!(click(&mut app, &[]), Secondary::Hand);
}

/// An offer to break is kept for the left mouse button even when the prompt shows another action
/// first, as a chest that opens and breaks; with no offer the next frame, the button swings again.
#[test]
fn the_left_button_breaks_what_was_offered() {
    let mut app = app();
    let mut interact = app.world_mut().resource_mut::<Interact>();
    interact.offer(Verb::Open, "chest");
    interact.offer(Verb::Stone, "chest");
    app.update();
    let interact = app.world().resource::<Interact>();
    assert!(interact.is(Verb::Open) && interact.digs());
    app.update();
    assert!(!app.world().resource::<Interact>().digs());
}
