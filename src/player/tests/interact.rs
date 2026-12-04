//! Tests of the use button: one press of the right mouse button does one thing, the action the
//! prompt names, and no key of the keyboard does any.

use bevy::prelude::*;

use crate::player::{Interact, Interacting, Offer, SECONDARY, Verb};

/// Returns an app that settles the offers and reads the right mouse button each frame, with a
/// keyboard and a mouse.
fn app() -> App {
    let mut app = App::new();
    app.add_plugins(Interacting)
        .init_resource::<ButtonInput<KeyCode>>()
        .init_resource::<ButtonInput<MouseButton>>();
    app
}

/// Offers each of `verbs` this frame and runs the frame after, where the offers are settled and
/// the buttons read.
fn offer(app: &mut App, verbs: &[Verb]) {
    let mut interact = app.world_mut().resource_mut::<Interact>();
    verbs.iter().for_each(|verb| interact.offer(*verb, "it"));
    app.update();
}

/// Returns the actions of `shared` a press acts on this frame.
fn fired(app: &App, shared: &[Verb]) -> Vec<Verb> {
    let interact = app.world().resource::<Interact>();
    let acts = |verb: &&Verb| interact.pressed(**verb);
    shared.iter().filter(acts).copied().collect()
}

/// With a spear in a carcass beside the ship, the right mouse button pulls the spear and does
/// nothing else; with the spear out it cuts; with nothing to cut it boards; seated it leaves. Each
/// press fires exactly one action.
#[test]
fn one_press_does_the_one_thing_the_prompt_names() {
    let mut app = app();
    let shared = [
        Verb::Pull,
        Verb::Carve,
        Verb::Take,
        Verb::Open,
        Verb::Board,
        Verb::Leave,
    ];
    for (offered, wanted) in [
        (&shared[..], Verb::Pull),
        (&shared[1..], Verb::Carve),
        (&shared[2..], Verb::Take),
        (&shared[3..], Verb::Open),
        (&shared[4..], Verb::Board),
        (&[Verb::Leave, Verb::Stone, Verb::Mend][..], Verb::Leave),
    ] {
        app.world_mut()
            .resource_mut::<ButtonInput<MouseButton>>()
            .press(SECONDARY);
        offer(&mut app, offered);
        assert_eq!(fired(&app, &shared), [wanted], "offered {offered:?}");
        let mut buttons = app.world_mut().resource_mut::<ButtonInput<MouseButton>>();
        buttons.release(SECONDARY);
        app.update();
        app.world_mut()
            .resource_mut::<ButtonInput<MouseButton>>()
            .reset_all();
    }
}

/// F, the interact key of old, opens no door, chest or station, takes nothing and boards nothing:
/// only the right mouse button uses what the prompt names.
#[test]
fn the_f_key_uses_nothing() {
    let mut app = app();
    let every = [
        Verb::Pull,
        Verb::Carve,
        Verb::Take,
        Verb::Door,
        Verb::Repair,
        Verb::Open,
        Verb::Board,
        Verb::Leave,
    ];
    for verb in every {
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::KeyF);
        offer(&mut app, &[verb]);
        assert!(app.world().resource::<Interact>().is(verb), "{verb:?}");
        assert_eq!(fired(&app, &every), Vec::<Verb>::new(), "F did {verb:?}");
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .reset_all();
    }
}

/// An action that is no longer offered leaves the prompt on the next frame, and the key then does
/// nothing; the name of what the action acts on reaches the prompt.
#[test]
fn an_offer_lasts_one_frame_and_keeps_its_name() {
    let mut app = app();
    app.world_mut()
        .resource_mut::<Interact>()
        .offer(Verb::Carve, "thigh");
    app.update();
    let chosen = app.world().resource::<Interact>().chosen();
    let thigh = Offer {
        verb: Verb::Carve,
        thing: "thigh",
        grams: None,
        down: None,
    };
    assert_eq!(chosen, Some(thigh));
    app.update();
    let interact = app.world().resource::<Interact>();
    assert_eq!(interact.chosen(), None);
    assert!(!interact.is(Verb::Carve));
}
