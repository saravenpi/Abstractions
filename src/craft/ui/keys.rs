//! The keys of the open screen: Tab to the next tab, the arrows through the pack, the intents and
//! the cards, the categories and the recipes, the number keys for the hotbar, and the actions of
//! each tab. The guide has no action of its own but Track. Each action is a
//! [`Bind`]: the button that shows it on screen carries the same label and key. `legend` names
//! the moves that have no button.

use bevy::prelude::*;

use super::bench::{Listing, Pane, step_intent};
use super::catalog_panel::chosen;
use super::catalog_ui::filtered_recipes;
use super::click::Press;
use super::deeds::Deed;
use super::grid::stepped;
use super::link::{GOTO_KEY, TRACK_KEY};
use crate::craft::build::catalog::Category;
use crate::craft::pack::BAR_SLOTS;
use crate::craft::wield::pressed;
use crate::ui::Icon;

/// Key that drops the chosen item of the pack, one of a stack, and the whole stack with Ctrl, as
/// the drop key does on foot by default.
pub const DROP_KEY: KeyCode = KeyCode::KeyQ;

/// One action of a pane: what it does, how its button shows it, and its key.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Bind {
    /// What it does.
    pub press: Press,
    /// The icon of its button.
    pub icon: Option<Icon>,
    /// The word of its button.
    pub label: &'static str,
    /// Its key. The button names it as the keyboard layout of the player prints it.
    pub code: KeyCode,
}

/// The actions of the pack pane: Hold, Sort, Drop.
pub const PACK_BINDS: [Bind; 3] = [
    Bind {
        press: Press::Hold,
        icon: None,
        label: "Hold",
        code: KeyCode::Enter,
    },
    Bind {
        press: Press::SortPack,
        icon: Some(Icon::Shuffle),
        label: "Sort",
        code: KeyCode::KeyS,
    },
    Bind {
        press: Press::Drop,
        icon: Some(Icon::Trash),
        label: "Drop",
        code: DROP_KEY,
    },
];

/// The actions of the workshop pane, on the focused card. Make comes first: it is the primary one.
pub const MAKE_BINDS: [Bind; 4] = [
    Bind {
        press: Press::Make,
        icon: Some(Icon::Plus),
        label: "Make",
        code: KeyCode::Enter,
    },
    Bind {
        press: Press::Head,
        icon: Some(Icon::Shuffle),
        label: "Other head",
        code: KeyCode::KeyH,
    },
    Bind {
        press: Press::Shaft,
        icon: Some(Icon::Shuffle),
        label: "Other shaft",
        code: KeyCode::KeyJ,
    },
    Bind {
        press: Press::Treat,
        icon: None,
        label: "Treat",
        code: KeyCode::KeyT,
    },
];

/// The actions of the workshop pane on the focused recipe of the catalog: one vocabulary with
/// the tools, Make. The last one makes as many as the pack covers.
pub const RECIPE_BINDS: [Bind; 3] = [
    Bind {
        press: Press::CraftBatch(1),
        icon: Some(Icon::Plus),
        label: "Make",
        code: KeyCode::Enter,
    },
    Bind {
        press: Press::CraftBatch(5),
        icon: None,
        label: "Make 5",
        code: KeyCode::KeyC,
    },
    Bind {
        press: Press::CraftBatch(0),
        icon: None,
        label: "Make all",
        code: KeyCode::KeyM,
    },
];

/// Key that takes the next ore a recipe is made of, as its button shows it.
pub const ORE_KEY: KeyCode = KeyCode::KeyO;

/// Returns the actions of `pane`: on Craft, those of a tool card under the Tools `category` and
/// those of a recipe under any other. The guide makes nothing, so it has none.
pub fn binds(pane: Pane, category: Category) -> &'static [Bind] {
    match (pane, category) {
        (Pane::Pack, _) => &PACK_BINDS,
        (Pane::Craft, Category::Tools) => &MAKE_BINDS,
        (Pane::Craft, _) => &RECIPE_BINDS,
        (Pane::Recipes, _) => &[],
    }
}

/// Returns the sum of the moves of the keys pressed this frame among `moves`.
fn moved(keys: &ButtonInput<KeyCode>, moves: &[(KeyCode, isize)]) -> isize {
    moves
        .iter()
        .filter(|(k, _)| keys.just_pressed(*k))
        .map(|(_, by)| by)
        .sum()
}

/// Opens the next tab on Tab, moves through slots, intents and cards, or categories and recipes
/// with the arrow keys.
pub(super) fn step(keys: Res<ButtonInput<KeyCode>>, mut deed: Deed) {
    if keys.just_pressed(KeyCode::Tab) {
        let next = deed.bench.pane.next();
        deed.open_pane(next);
        return;
    }
    let down = moved(&keys, &[(KeyCode::ArrowDown, 1), (KeyCode::ArrowUp, -1)]);
    let side = moved(&keys, &[(KeyCode::ArrowRight, 1), (KeyCode::ArrowLeft, -1)]);
    if down == 0 && side == 0 {
        return;
    }
    let tools = deed.bench.category == Category::Tools;
    match deed.bench.pane {
        Pane::Pack => {
            if let Some(cur) = deed.bench.selected_slot.filter(|s| *s >= BAR_SLOTS) {
                let next = stepped(cur, (down, side), deed.pack.capacity());
                deed.bench.selected_slot = Some(next);
            } else if down != 0 {
                let last = deed.lines().len().saturating_sub(1);
                deed.bench.cursor = deed.bench.cursor.saturating_add_signed(down).min(last);
            }
        }
        Pane::Craft if tools => {
            let pick = (deed.bench.pick as isize + down).rem_euclid(3) as usize;
            let intent = step_intent(deed.bench.intent, side);
            deed.ask(intent, pick);
        }
        Pane::Craft | Pane::Recipes => deed.browse(down, side),
    }
}

impl Deed<'_> {
    /// Moves through the categories of the open tab with the side arrows, `side`, and through
    /// its recipes with the up and down arrows, `down`, wrapping around.
    fn browse(&mut self, down: isize, side: isize) {
        let listing = self.bench.listing(self.here.station());
        let shown = listing.categories();
        if side != 0 {
            let at = shown.iter().position(|c| *c == self.bench.category);
            let at = at.unwrap_or(0) as isize;
            self.pick_category(shown[(at + side).rem_euclid(shown.len() as isize) as usize]);
        }
        let mineral = self.bench.bullet_mineral;
        let len = filtered_recipes(listing, self.bench.category, &self.pack, mineral).len();
        if down != 0 && len > 0 {
            let at = self.bench.recipe_idx as isize + down;
            self.bench.recipe_idx = at.rem_euclid(len as isize) as usize;
        }
    }

    /// Opens the tab `pane` and keeps the chosen recipe chosen when its list shows it, else
    /// chooses its first. The guide has no Tools nor Craftable category: it opens on All.
    pub fn open_pane(&mut self, pane: Pane) {
        let kept = chosen(&self.pack, &self.bench, self.here.station()).map(|bp| bp.id);
        let shown = Listing::of(pane, self.here.station()).categories();
        if !shown.contains(&self.bench.category) {
            self.bench.category = Category::All;
        }
        self.bench.pane = pane;
        self.bench.recipe_idx = 0;
        let spots = [(pane, self.bench.category), (pane, Category::All)];
        if let Some((_, category, at)) = kept.and_then(|id| self.find(id, &spots)) {
            (self.bench.category, self.bench.recipe_idx) = (category, at);
        }
    }
}

/// Runs the action whose key was pressed this frame in the pane the keys drive, and the number
/// keys of the hotbar.
pub(super) fn act(keys: Res<ButtonInput<KeyCode>>, mut deed: Deed) {
    if keys.get_just_pressed().next().is_none() {
        return;
    }
    if let Some(slot) = pressed(&keys) {
        deed.press(Press::Slot(slot));
    }
    let (pane, category) = (deed.bench.pane, deed.bench.category);
    let recipes = pane == Pane::Recipes || (pane == Pane::Craft && category != Category::Tools);
    if recipes && keys.just_pressed(ORE_KEY) {
        deed.press(Press::CycleMineral);
    }
    if recipes && keys.just_pressed(TRACK_KEY) {
        deed.press(Press::Track);
    }
    let go = recipes && keys.just_pressed(GOTO_KEY);
    if let Some(id) = go.then(|| deed.link()).flatten() {
        deed.press(Press::Goto(id));
    }
    let all = binds(pane, category).iter();
    for bind in all.filter(|b| keys.just_pressed(b.code)) {
        deed.press(bind.press);
    }
}
