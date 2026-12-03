//! What a click on the screen does: every button of the screen carries a [`Press`], and the one
//! observer runs it through the same deeds the keys run. The cells items sit in are not buttons:
//! the mouse clicks and drags them through `drag` and `point`.

use bevy::prelude::*;
use bevy::ui_widgets::Activate;

use super::bench::Pane;
use super::deeds::Deed;
use crate::craft::build::Intent;
use crate::craft::build::catalog::Category;

/// What a button of the screen does when it is activated.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub enum Press {
    /// Opens the tab of this pane.
    Pane(Pane),
    /// Sorts and compacts the stacks of the pack grid.
    SortPack,
    /// Selects a crafting category tab in the Workshop.
    Category(Category),
    /// Focuses an explicit crafting recipe in the current category list.
    Recipe(usize),
    /// Crafts `N` batches of the focused recipe (`0` means Craft Max).
    CraftBatch(u16),
    /// Cycles the mineral used when crafting bullets.
    CycleMineral,
    /// Chooses the recipe of this id, the one that makes a missing ingredient.
    Goto(&'static str),
    /// Tracks the chosen recipe on the HUD, or stops tracking it.
    Track,
    /// Asks the workshop for this intent.
    Intent(Intent),
    /// Focuses the tool card at this index.
    Card(usize),
    /// Holds the selected tool.
    Hold,
    /// Puts the selected tool or stack of the pack down on the ground, half the stack with Shift.
    Drop,
    /// Makes the focused tool.
    Make,
    /// Swaps the head material of the focused tool for the next one carried.
    Head,
    /// Swaps the shaft material of the focused tool for the next one carried.
    Shaft,
    /// Treats the head material of the focused tool.
    Treat,
    /// Puts the selected or the new tool in the hotbar slot at this index, or holds the slot.
    Slot(usize),
    /// Closes the screen.
    Close,
}

/// Runs the press of the activated button, if it carries one.
pub(super) fn on_activate(event: On<Activate>, presses: Query<&Press>, mut deed: Deed) {
    if let Ok(press) = presses.get(event.entity) {
        deed.press(*press);
    }
}
