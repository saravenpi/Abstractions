//! Tests that every action of the screen shows its key: each button names its key, no two actions
//! of a pane share one, and every move of the keys, every gesture of the mouse and every press
//! has a hint in the legend of its pane or a button with its key.

use bevy::prelude::KeyCode;

use super::bench::Pane;
use super::click::Press;
use super::keys::{Bind, ORE_KEY, PACK_BINDS, RECIPE_BINDS, binds};
use super::legend::{Hint, of};
use super::link::{GOTO_KEY, TRACK_KEY};
use super::open::first_pane;
use crate::craft::build::catalog::Category;
use crate::settings::{KeyLabels, Keymap};

/// The two tabs of the screen with actions of their own: the pack and the recipes of Craft. The
/// guide has none, see `the_guide_offers_track_and_no_make`.
const PANES: [Pane; 2] = [Pane::Pack, Pane::Craft];

/// The presses the Pack tab runs.
const ON_PACK: [Press; 7] = [
    Press::Pane(Pane::Craft),
    Press::SortPack,
    Press::Hold,
    Press::Dress,
    Press::Drop,
    Press::Slot(0),
    Press::Close,
];

/// The presses the Craft tab runs on a recipe of the catalog.
const ON_RECIPES: [Press; 8] = [
    Press::Pane(Pane::Recipes),
    Press::Category(Category::All),
    Press::Recipe(0),
    Press::CraftBatch(1),
    Press::CraftBatch(5),
    Press::CraftBatch(0),
    Press::CycleMineral,
    Press::Slot(0),
];

/// Returns the hints of `legend` as a QWERTY keyboard reads them: the words, then the key.
fn read(legend: &[Hint]) -> Vec<(&'static str, String)> {
    let (map, labels) = (Keymap::default(), KeyLabels::default());
    let said = |(words, key): &Hint| (*words, key.words(&map, &labels));
    legend.iter().map(said).collect()
}

/// Returns whether the screen shows how to do `press` in the pane of `legend`: a button of
/// `buttons` with its key, or a hint of the legend with these words. The button of the ore and
/// Close each carry their own key where they are built.
fn shown(press: Press, buttons: &[Bind], legend: &[Hint]) -> bool {
    let words = match press {
        Press::Pane(Pane::Pack) => "Pack",
        Press::Pane(Pane::Craft) => "Craft",
        Press::Pane(Pane::Recipes) => "Recipes",
        Press::Category(_) => "Category",
        Press::Recipe(_) => "Recipe",
        Press::Slot(_) => "Slot",
        Press::CycleMineral | Press::Close | Press::Goto(_) | Press::Track => return true,
        Press::SortPack | Press::Hold | Press::Dress | Press::Drop | Press::CraftBatch(_) => "",
    };
    let button = buttons.iter().any(|bind| bind.press == press);
    button || legend.iter().any(|(said, _)| *said == words)
}

/// Every action of each pane has a word on its button and its own key: those of the pack and of
/// a recipe of the catalog. The key that takes the next ore is none of the keys of a recipe.
#[test]
fn every_action_shows_its_own_key() {
    for pane in PANES {
        let all = binds(pane);
        assert!(!all.is_empty(), "{pane:?}");
        for (at, bind) in all.iter().enumerate() {
            assert!(!bind.label.is_empty(), "{bind:?}");
            let twin = all[at + 1..].iter().any(|other| other.code == bind.code);
            assert!(!twin, "{pane:?}: {} shares its key", bind.label);
        }
    }
    assert!(RECIPE_BINDS.iter().all(|bind| bind.code != ORE_KEY));
    for key in [GOTO_KEY, TRACK_KEY] {
        assert!(RECIPE_BINDS.iter().all(|bind| bind.code != key) && key != ORE_KEY);
    }
}

/// Make is the first action of the Craft tab, on Enter, so its button leads the bar. A tool or a
/// weapon has no action of its own: H, J and T are no keys of the Craft tab.
#[test]
fn make_leads_the_workshop() {
    let first = RECIPE_BINDS[0];
    assert_eq!(first.press, Press::CraftBatch(1));
    assert_eq!((first.label, first.code), ("Make", KeyCode::Enter));
    for key in [KeyCode::KeyH, KeyCode::KeyJ, KeyCode::KeyT] {
        assert!(binds(Pane::Craft).iter().all(|bind| bind.code != key));
    }
}

/// The legend of each pane names Tab, the arrows it reads and the number keys of the hotbar, each
/// with a word, and the pack names Ctrl with the drop key. No hint is said twice.
#[test]
fn every_move_is_in_the_legend() {
    let sides = ["Tab", "Left Right", "Up Down", "1-6"].as_slice();
    let wanted = [["Tab", "Arrows", "1-6", "Ctrl + Q"].as_slice(), sides];
    for (pane, keys) in PANES.into_iter().zip(wanted) {
        let legend = read(&of(pane));
        assert!(
            legend
                .iter()
                .all(|(words, _)| *words != "Intent" && *words != "Tool")
        );
        for (at, (words, key)) in legend.iter().enumerate() {
            assert!(!words.is_empty() && !key.is_empty(), "{pane:?}");
            let twin = legend[at + 1..].iter().any(|(other, _)| other == words);
            assert!(!twin, "{pane:?}: {words} is said twice");
        }
        for key in keys {
            let named = legend.iter().any(|(_, named)| named == key);
            assert!(named, "{pane:?}: {key}");
        }
    }
}

/// Every gesture of the mouse has a hint. On the Pack tab: a click, a drag, a drag and a click
/// of the right button, and a click with Shift. On the Craft tab, where the only cells are
/// those of the hotbar: a click, a drag, and a drag and a click of the right button.
#[test]
fn every_gesture_of_the_mouse_is_in_the_legend() {
    let bar = ["Click", "Drag", "Right drag", "Right click"].as_slice();
    let pack = ["Click", "Drag", "Right drag", "Right click", "Shift click"].as_slice();
    for (pane, gestures) in PANES.into_iter().zip([pack, bar]) {
        let legend = read(&of(pane));
        for gesture in gestures {
            let named = legend.iter().any(|(_, named)| named == gesture);
            assert!(named, "{pane:?}: {gesture}");
        }
    }
}

/// Every press the screen runs is shown where it works: on a button with its key, or as a hint
/// of the legend of its pane.
#[test]
fn every_press_has_a_hint() {
    let cases = [
        (&PACK_BINDS[..], &ON_PACK[..]),
        (&RECIPE_BINDS[..], &ON_RECIPES[..]),
    ];
    for (pane, (buttons, presses)) in PANES.into_iter().zip(cases) {
        let legend = of(pane);
        for press in presses {
            assert!(shown(*press, buttons, &legend), "{pane:?}: {press:?}");
        }
    }
}

/// The screen opens on the pack, and on Craft when the right mouse button asked at a station.
#[test]
fn the_interact_key_at_a_station_opens_the_craft_tab() {
    assert_eq!(first_pane(false), Pane::Pack);
    assert_eq!(first_pane(true), Pane::Craft);
}
