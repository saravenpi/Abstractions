//! Tests that every action of the screen shows its key: each button names its key, no two actions
//! of a pane share one, and every move of the keys, every gesture of the mouse and every press
//! has a hint in the legend of its pane or a button with its key.

use bevy::prelude::KeyCode;

use super::bench::Pane;
use super::click::Press;
use super::keys::{Bind, MAKE_BINDS, ORE_KEY, PACK_BINDS, RECIPE_BINDS, binds};
use super::legend::{Hint, of};
use super::link::{GOTO_KEY, TRACK_KEY};
use super::open::first_pane;
use crate::craft::build::Intent;
use crate::craft::build::catalog::Category;
use crate::settings::{KeyLabels, Keymap};

/// The three legends of the screen with actions of their own: the pack, the tools of the Craft
/// tab and its recipes. The guide has none, see `the_guide_offers_track_and_no_make`.
const PANES: [(Pane, Category); 3] = [
    (Pane::Pack, Category::Tools),
    (Pane::Craft, Category::Tools),
    (Pane::Craft, Category::All),
];

/// The presses the Pack tab runs.
const ON_PACK: [Press; 6] = [
    Press::Pane(Pane::Craft),
    Press::SortPack,
    Press::Hold,
    Press::Drop,
    Press::Slot(0),
    Press::Close,
];

/// The presses the Craft tab runs on a tool card.
const ON_TOOLS: [Press; 8] = [
    Press::Pane(Pane::Recipes),
    Press::Intent(Intent::Cut),
    Press::Card(0),
    Press::Make,
    Press::Head,
    Press::Shaft,
    Press::Treat,
    Press::Slot(0),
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
        Press::Intent(_) => "Intent",
        Press::Card(_) => "Tool",
        Press::Slot(_) => "Slot",
        Press::CycleMineral | Press::Close | Press::Goto(_) | Press::Track => return true,
        Press::SortPack | Press::Hold | Press::Drop | Press::CraftBatch(_) => "",
        Press::Make | Press::Head | Press::Shaft | Press::Treat => "",
    };
    let button = buttons.iter().any(|bind| bind.press == press);
    button || legend.iter().any(|(said, _)| *said == words)
}

/// Every action of each pane has a word on its button and its own key: those of the pack, of a
/// tool card and of a recipe of the catalog. The key that takes the next ore is none of the
/// keys of a recipe.
#[test]
fn every_action_shows_its_own_key() {
    for (pane, category) in PANES {
        let all = binds(pane, category);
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

/// Make is the first action of the workshop, on Enter, for a tool and for a recipe, so its
/// button leads the bar.
#[test]
fn make_leads_the_workshop() {
    assert_eq!(MAKE_BINDS[0].press, Press::Make);
    assert_eq!(RECIPE_BINDS[0].press, Press::CraftBatch(1));
    for first in [MAKE_BINDS[0], RECIPE_BINDS[0]] {
        assert_eq!((first.label, first.code), ("Make", KeyCode::Enter));
    }
}

/// The legend of each pane names Tab, the arrows it reads and the number keys of the hotbar, each
/// with a word, and the pack names Ctrl with the drop key. No hint is said twice.
#[test]
fn every_move_is_in_the_legend() {
    let sides = ["Tab", "Left Right", "Up Down", "1-6"].as_slice();
    let wanted = [
        ["Tab", "Arrows", "1-6", "Ctrl + Q"].as_slice(),
        sides,
        sides,
    ];
    for ((pane, category), keys) in PANES.into_iter().zip(wanted) {
        let legend = read(&of(pane, category));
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
    for ((pane, category), gestures) in PANES.into_iter().zip([pack, bar, bar]) {
        let legend = read(&of(pane, category));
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
        (&MAKE_BINDS[..], &ON_TOOLS[..]),
        (&RECIPE_BINDS[..], &ON_RECIPES[..]),
    ];
    for ((pane, category), (buttons, presses)) in PANES.into_iter().zip(cases) {
        let legend = of(pane, category);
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
