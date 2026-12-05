//! Tests of the owner's rule for keys since the redesign: actions are buttons in the detail
//! panel, which show no key, and the line of keys at the bottom names at most three gestures
//! that no button shows. This replaces the rule of one hint for every key.

use bevy::prelude::KeyCode;

use super::bench::Pane;
use super::click::Press;
use super::grid_detail::offers::offers;
use super::keys::{ORE_KEY, PACK_BINDS, RECIPE_BINDS, binds};
use super::legend::{MOST, of};
use super::link::{GOTO_KEY, TRACK_KEY};
use super::open::first_pane;
use crate::craft::pack::{Pack, SlotEntry};
use crate::craft::stage::knife;
use crate::settings::{KeyLabels, Keymap};

/// Every tab of the screen.
const PANES: [Pane; 3] = [Pane::Pack, Pane::Craft, Pane::Recipes];

/// The line of keys of every tab names at most three gestures, each with words and a key, and
/// says none twice.
#[test]
fn the_line_of_keys_names_three_at_most() {
    let (map, labels) = (Keymap::default(), KeyLabels::default());
    for pane in PANES {
        let line = of(pane);
        assert!(!line.is_empty() && line.len() <= MOST, "{pane:?}");
        for (at, (words, key)) in line.iter().enumerate() {
            assert!(!words.is_empty() && !key.words(&map, &labels).is_empty());
            let twin = line[at + 1..].iter().any(|(other, _)| other == words);
            assert!(!twin, "{pane:?}: {words} is said twice");
        }
    }
}

/// The keys of an action are its own within its tab, and the keys of the ore, of Go to and of
/// Track are none of the keys of a recipe.
#[test]
fn every_action_keeps_its_own_key() {
    for pane in [Pane::Pack, Pane::Craft] {
        let all = binds(pane);
        for (at, bind) in all.iter().enumerate() {
            let twin = all[at + 1..].iter().any(|other| other.code == bind.code);
            assert!(!twin, "{pane:?}: {} shares its key", bind.label);
        }
    }
    for key in [ORE_KEY, GOTO_KEY, TRACK_KEY] {
        assert!(RECIPE_BINDS.iter().all(|bind| bind.code != key));
    }
}

/// A chosen tool offers every action of the keys of the pack but Sort, which stands over the
/// grid, as a button: Hold first and filled, then the move to the pack, Dress and Drop. No
/// button shows its key: the line at the bottom holds the hints.
#[test]
fn a_chosen_tool_offers_its_actions_as_buttons() {
    let mut pack = Pack::default();
    let id = knife(&mut pack);
    let at = pack
        .grid
        .iter()
        .position(|e| *e == Some(SlotEntry::Tool(id)));
    let list = offers(&pack, at);
    let presses: Vec<Press> = list.iter().map(|(press, _)| *press).collect();
    for bind in PACK_BINDS.iter().filter(|b| b.press != Press::SortPack) {
        assert!(presses.contains(&bind.press), "{:?}", bind.press);
    }
    assert_eq!(presses[0], Press::Hold);
    assert!(list.iter().all(|(_, offer)| offer.key.is_none()));
    assert!(presses.contains(&Press::Send));
    assert!(offers(&pack, None).is_empty());
}

/// Make is the first action of the Craft tab, on Enter. A tool or a weapon has no action of its
/// own there: H, J and T are no keys of the Craft tab.
#[test]
fn make_leads_the_workshop() {
    let first = RECIPE_BINDS[0];
    assert_eq!(first.press, Press::CraftBatch(1));
    assert_eq!((first.label, first.code), ("Make", KeyCode::Enter));
    for key in [KeyCode::KeyH, KeyCode::KeyJ, KeyCode::KeyT] {
        assert!(binds(Pane::Craft).iter().all(|bind| bind.code != key));
    }
}

/// The screen opens on the pack, and on Craft when the right mouse button asked at a station.
#[test]
fn the_interact_key_at_a_station_opens_the_craft_tab() {
    assert_eq!(first_pane(false), Pane::Pack);
    assert_eq!(first_pane(true), Pane::Craft);
}

/// The line of keys of Craft and of the guide names the arrows and the gesture that gathers, the
/// one thing a recipe asks that no button on the screen does, and not the tabs, which are
/// buttons.
#[test]
fn the_recipe_line_names_how_to_gather() {
    for pane in [Pane::Craft, Pane::Recipes] {
        let words: Vec<&str> = of(pane).iter().map(|(words, _)| *words).collect();
        assert!(words.contains(&"Break, chop or dig"), "{pane:?}");
        assert!(!words.contains(&"Next tab"), "{pane:?}");
    }
}
