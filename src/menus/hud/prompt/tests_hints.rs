//! The HUD shows three key hints at most wherever the player is. The prompt line names one
//! action, and a second only for a passenger of a landed ship who may take the empty pilot seat.
//! The dig mode line names its key only on foot with a pick in hand. The quest tracker names the
//! key of its step. No instrument of the ship names a key, see `tests_icons`.

use super::super::context::{Context, Element, shown};
use super::other;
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
