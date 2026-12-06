//! The HUD shows three key hints at most wherever the player is. The prompt line names one
//! action, and a second only in a landed ship: a passenger may take the empty pilot seat, and a
//! pilot opens the hold beside leaving. In flight the hold is the one hint of the cockpit.
//! The dig mode line names its key only on foot with a pick in hand. The quest tracker names the
//! key of its step. No instrument of the ship names a key, see `tests_icons`.

use bevy::prelude::KeyCode;

use super::super::context::{Context, Element, shown};
use super::cue::Cue;
use super::other;
use super::said::{OPEN_HOLD, State, with_hold};
use crate::player::{Offer, Verb};
use crate::settings::Keymap;

/// Every place the HUD knows.
const CONTEXTS: [Context; 10] = [
    Context::OnFoot,
    Context::Swimming,
    Context::Gliding,
    Context::ShipLanded,
    Context::ShipAir,
    Context::ShipOrbit,
    Context::ShipSpace,
    Context::ShipBetween,
    Context::Warp,
    Context::Menu,
];

/// Returns the most keycaps the HUD shows at once in `context`: the prompt, its second hint, the
/// dig mode line under the prompt, and the quest tracker.
fn most(context: Context) -> usize {
    let set = shown(context);
    let prompt = usize::from(set.contains(Element::Prompt));
    let second = usize::from(context == Context::ShipLanded);
    let dig = usize::from(matches!(context, Context::OnFoot | Context::Swimming));
    prompt * (1 + second + dig) + usize::from(set.contains(Element::Tracker))
}

/// No place shows more than three keycaps on the HUD.
#[test]
fn the_hud_shows_three_keys_at_most() {
    for context in CONTEXTS {
        assert!(most(context) <= 3, "{context:?}: {} keycaps", most(context));
    }
}

/// Every verb the prompt offers.
const VERBS: [Verb; 11] = [
    Verb::Pull,
    Verb::Carve,
    Verb::Take,
    Verb::Door,
    Verb::Repair,
    Verb::Open,
    Verb::Board,
    Verb::Leave,
    Verb::Stone,
    Verb::Mend,
    Verb::Helm,
];

/// Only a passenger who may take the empty pilot seat gets a second hint. A chest, a workbench or
/// anything else names one action: its break click is never named beside it.
#[test]
fn only_a_passenger_gets_a_second_hint() {
    let keys = Keymap::default();
    let things = [
        "chest",
        "workbench",
        "workshop",
        "helm",
        "",
        "tree",
        "ground",
    ];
    for (verb, thing) in VERBS
        .into_iter()
        .flat_map(|verb| things.map(|thing| (verb, thing)))
    {
        let offer = Offer {
            verb,
            thing,
            grams: None,
            down: None,
        };
        let second = other(offer, &keys).is_some();
        assert_eq!(
            second,
            verb == Verb::Leave && thing == "helm",
            "{verb:?} {thing}"
        );
    }
}

/// In the cockpit the pack key opens the hold: the one hint in flight, beside leaving once
/// landed, and never a third when the line already has two. Without a hold it names nothing.
#[test]
fn the_cockpit_names_the_hold_where_there_is_room() {
    let key = Keymap::default().pack;
    let hold = Some((Cue::Key(key), OPEN_HOLD.to_string()));
    let mut flying = State::default();
    with_hold(&mut flying, Some(key));
    assert_eq!((flying.act.clone(), flying.also), (hold.clone(), None));
    let leave = Some((Cue::Key(KeyCode::KeyF), "Leave the ship".to_string()));
    let mut landed = State {
        act: leave.clone(),
        ..State::default()
    };
    with_hold(&mut landed, Some(key));
    assert_eq!(
        (landed.act.clone(), landed.also.clone()),
        (leave.clone(), hold)
    );
    let full = landed.clone();
    with_hold(&mut landed, Some(key));
    assert_eq!(landed, full);
    let mut none = State::default();
    with_hold(&mut none, None);
    assert_eq!(none, State::default());
}
