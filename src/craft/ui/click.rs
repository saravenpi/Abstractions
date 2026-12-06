//! What a click on the screen does: every button of the screen carries a [`Press`], and the one
//! observer runs it through the same deeds the keys run. The cells items sit in are not buttons:
//! the mouse clicks and drags them through `drag` and `point`.

use bevy::prelude::*;
use bevy::ui_widgets::Activate;

use super::bench::Pane;
use super::deeds::Deed;
use super::stock::Group;
use crate::craft::build::catalog::Category;

/// What a button of the screen does when it is activated.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub enum Press {
    /// Opens the tab of this pane.
    Pane(Pane),
    /// Shows this group alone in the list of the pack, or every group.
    Group(Option<Group>),
    /// Chooses this slot of the pack, as a click on its row does.
    Pick(usize),
    /// Sends the chosen slot across, as a click with Shift does: onto the doll or the back where
    /// it is worn, else between the hotbar and the pack.
    Send,
    /// Puts the whole stack of the chosen slot down on the ground.
    DropAll,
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
    /// Holds the selected tool.
    Hold,
    /// Dresses the edge of the selected tool at a workshop or a workbench.
    Dress,
    /// Puts the selected tool or stack of the pack down on the ground, half the stack with Shift.
    Drop,
    /// Sends the item under the pointer or the chosen slot of the pack to the hotbar slot at this
    /// index, or holds that slot.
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
