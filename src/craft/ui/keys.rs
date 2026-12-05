//! The keys of the open screen: Tab to the next tab, the arrows through the groups and the rows
//! of the pack, the categories and the recipes, the number keys for the hotbar, and the actions of
//! each tab. The guide has no action of its own but Track. Each action is a
//! [`Bind`]: the button that shows it on screen carries the same label and key. `legend` names
//! the moves that have no button.

use bevy::prelude::*;

use super::bench::{Listing, Pane};
use super::catalog_panel::chosen;
use super::catalog_ui::filtered_recipes;
use super::click::Press;
use super::deeds::Deed;
use super::link::{GOTO_KEY, TRACK_KEY};
use super::stock::{Group, slots};
use crate::craft::build::catalog::Category;
use crate::craft::wield::pressed;
use crate::ui::{Icon, pick_step};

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

/// The actions of the pack pane: Hold, Sort, Drop, and Dress, which knaps or hones the edge of the
/// chosen tool again at a workshop or a workbench.
pub const PACK_BINDS: [Bind; 4] = [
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
    Bind {
        press: Press::Dress,
        icon: Some(Icon::Repair),
        label: "Dress",
        code: KeyCode::KeyD,
    },
];

/// The actions of the Craft tab on the focused recipe of the catalog. Make comes first: it is the
/// primary one. The last one makes as many as the pack covers.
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

/// Returns the actions of `pane`: those of the pack, or on Craft those of a recipe. The guide
/// makes nothing, so it has none.
pub fn binds(pane: Pane) -> &'static [Bind] {
    match pane {
        Pane::Pack => &PACK_BINDS,
        Pane::Craft => &RECIPE_BINDS,
        Pane::Recipes => &[],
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

/// Opens the next tab on Tab, and moves through slots, or categories and recipes, with the arrow
/// keys.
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
    match deed.bench.pane {
        Pane::Pack => deed.walk(down, side),
        Pane::Craft | Pane::Recipes => deed.browse(down, side),
    }
}

/// The group tabs of the list of the pack, in the order the side arrows move through them.
const GROUP_TABS: [Option<Group>; 5] = [
    None,
    Some(Group::Tools),
    Some(Group::Arms),
    Some(Group::Armour),
    Some(Group::Materials),
];

impl Deed<'_> {
    /// Moves through the group tabs of the pack with the side arrows, `side`, wrapping around,
    /// and through the rows of its list with the up and down arrows, `down`, held at its ends.
    fn walk(&mut self, down: isize, side: isize) {
        if side != 0 {
            let at = GROUP_TABS.iter().position(|g| *g == self.bench.group);
            let next = (at.unwrap_or(0) as isize + side).rem_euclid(GROUP_TABS.len() as isize);
            self.press(Press::Group(GROUP_TABS[next as usize]));
        }
        let slots = slots(&self.entries());
        if let Some(next) = pick_step(&slots, self.bench.selected_slot, down).filter(|_| down != 0)
        {
            self.bench.selected_slot = Some(next);
        }
    }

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
    /// chooses its first. The guide has no Craftable category: it opens on All.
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
    let pane = deed.bench.pane;
    let recipes = pane != Pane::Pack;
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
    let all = binds(pane).iter();
    for bind in all.filter(|b| keys.just_pressed(b.code)) {
        deed.press(bind.press);
    }
}
