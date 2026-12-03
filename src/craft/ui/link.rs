//! The links of the recipe panel: the hint under a missing ingredient, written for the planet
//! underfoot, with the pick key that gathers it or a button to the recipe that makes it, and the
//! button that tracks the chosen recipe on the HUD while the player gathers for it, on the Craft
//! tab and on the guide alike. A link to a recipe that cannot be made here opens the guide on it.

use bevy::prelude::*;

use super::bench::{Listing, Pane};
use super::catalog_panel::chosen;
use super::catalog_ui::filtered_recipes;
use super::click::Press;
use super::deeds::Deed;
use crate::craft::build::catalog::{Blueprint, Category, Ingredient};
use crate::craft::build::catalog_craft::ingredient_have;
use crate::craft::build::hint::{Hint, maker};
use crate::craft::matter::Mineral;
use crate::craft::pack::Pack;
use crate::ui::{Icon, Role, Tone, action, key_cap, text, theme};

/// Key that goes to the recipe of the first missing ingredient that is itself made.
pub const GOTO_KEY: KeyCode = KeyCode::KeyG;

/// Key that tracks the chosen recipe on the HUD, or stops tracking it.
pub const TRACK_KEY: KeyCode = KeyCode::KeyF;

/// Returns `node` shown when `on`, hidden otherwise.
fn shown_if(on: bool, node: Node) -> Node {
    let display = [Display::None, Display::Flex][usize::from(on)];
    Node { display, ..node }
}

/// Returns the hint row under an ingredient, shown while the pack is short of it: the words,
/// then the left mouse button held when it gathers the ingredient here, or a button to the recipe that makes
/// it, on [`GOTO_KEY`].
pub fn hint_row(hint: &Hint, short: bool) -> impl Bundle + use<> {
    let row = Node {
        flex_wrap: FlexWrap::Wrap,
        align_items: AlignItems::Center,
        column_gap: px(theme::S1),
        row_gap: px(theme::S1),
        ..default()
    };
    let key = (
        shown_if(hint.pick, Node::default()),
        children![key_cap("Hold left mouse")],
    );
    let (id, name) = hint.maker.map_or(("", ""), |bp| (bp.id, bp.name));
    let words = format!("Go to {name}");
    let go = (
        Press::Goto(id),
        action(Icon::ChevronRight, &words, GOTO_KEY, Tone::Plain),
    );
    let link = (
        shown_if(hint.maker.is_some(), Node::default()),
        children![go],
    );
    let said = text(hint.words.clone(), Role::Small, theme::TEXT_2);
    (shown_if(short, row), children![said, key, link])
}

/// Returns the button that tracks `bp` on the HUD, or stops tracking it when the book of `pack`
/// tracks it already, on [`TRACK_KEY`].
pub fn track_button(bp: &Blueprint, pack: &Pack) -> impl Bundle {
    let on = pack.book.tracked.as_deref() == Some(bp.id);
    let words = ["Track", "Stop tracking"][usize::from(on)];
    (
        Press::Track,
        action(Icon::Eye, words, TRACK_KEY, Tone::Plain),
    )
}

/// Returns the id of the recipe that makes the first ingredient of `bp` the pack is short of,
/// or nothing when no missing ingredient is made.
pub fn first_link(bp: &Blueprint, pack: &Pack, chosen: Mineral) -> Option<&'static str> {
    let short =
        |input: &&Ingredient| ingredient_have(pack, &input.need, chosen) < u32::from(input.count);
    let made = bp
        .inputs
        .iter()
        .filter(short)
        .find_map(|input| maker(&input.need));
    made.map(|maker| maker.id)
}

impl Deed<'_> {
    /// Returns the first of `spots`, each a tab and a category, whose list shows the recipe `id`,
    /// with where the list shows it.
    pub(super) fn find(
        &self,
        id: &str,
        spots: &[(Pane, Category)],
    ) -> Option<(Pane, Category, usize)> {
        let (station, mineral) = (self.here.station(), self.bench.bullet_mineral);
        spots.iter().find_map(|&(pane, category)| {
            let listing = Listing::of(pane, station);
            let listed = filtered_recipes(listing, category, &self.pack, mineral);
            let at = listed.iter().position(|bp| bp.id == id)?;
            Some((pane, category, at))
        })
    }

    /// Chooses the recipe `id` in the list of the open tab and category, else in the full list
    /// of the open tab, else in the guide when it cannot be made here. Nothing changes for a
    /// recipe no list shows.
    pub fn go_to(&mut self, id: &str) {
        let (pane, category) = (self.bench.pane, self.bench.category);
        let spots = [
            (pane, category),
            (pane, Category::All),
            (Pane::Recipes, Category::All),
        ];
        if let Some((pane, category, at)) = self.find(id, &spots) {
            (self.bench.pane, self.bench.category) = (pane, category);
            self.bench.recipe_idx = at;
        }
    }

    /// Returns the recipe [`GOTO_KEY`] goes to from the chosen recipe, if any.
    pub fn link(&self) -> Option<&'static str> {
        let bp = chosen(&self.pack, &self.bench, self.here.station())?;
        first_link(bp, &self.pack, self.bench.bullet_mineral)
    }

    /// Tracks the chosen recipe on the HUD, or stops tracking it when it is tracked.
    pub fn track(&mut self) {
        if let Some(bp) = chosen(&self.pack, &self.bench, self.here.station()) {
            self.pack.book.track(bp.id);
        }
    }
}
