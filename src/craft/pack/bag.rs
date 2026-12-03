//! The backpack worn on the back: how many slots the pack has, and putting a backpack on and off.
//!
//! A worn backpack adds whole rows after the 6x4 grid. It comes off only while those rows are
//! empty: nothing is ever dropped or lost by taking it off.

use std::iter::Chain;
use std::ops::Range;

use super::Pack;
use super::kept::Kept;
use super::slot::{BAR_SLOTS, COLUMNS, SlotEntry, TOTAL_SLOTS};
use crate::craft::matter::{Bag, Stuff};

/// Returns the number of slots of a pack whose robot wears `bag`.
fn slots(bag: Option<Bag>) -> usize {
    TOTAL_SLOTS + bag.map_or(0, Bag::rows) * COLUMNS
}

impl Pack {
    /// Returns the number of slots the pack has now: the 6 of the hotbar, the 24 of the grid and
    /// the rows of the worn backpack. Slot `i` is `grid[i]` for every `i` under it.
    pub fn capacity(&self) -> usize {
        self.grid.len()
    }

    /// Gives the grid the rows of the worn backpack when it has fewer, as after a load.
    pub(super) fn grow(&mut self) {
        let want = slots(self.backpack);
        if self.grid.len() < want {
            self.grid.resize(want, None);
        }
    }

    /// Returns the slots in the order things are taken out and armour is put away: the grid and the
    /// backpack rows, then the hotbar, so the hotbar keeps what the player put there longest.
    pub(super) fn stowing(&self) -> Chain<Range<usize>, Range<usize>> {
        (BAR_SLOTS..self.grid.len()).chain(0..BAR_SLOTS)
    }

    /// Returns the first free slot in stowing order.
    pub fn free_slot(&self) -> Option<usize> {
        self.stowing().find(|&i| self.grid[i].is_none())
    }

    /// Returns this pack wearing `bag` in place of what it wore, the old backpack stowed as an
    /// item, or why it cannot: the rows that go must be empty and the old backpack needs a slot. The
    /// views are synced before the old backpack is stowed, so a grid left empty is not refilled from
    /// a stale view of the backpack just put on.
    fn refit(mut self, bag: Option<Bag>) -> Result<Self, Kept> {
        let old = std::mem::replace(&mut self.backpack, bag);
        let left = slots(bag);
        if self.grid.iter().skip(left).any(Option::is_some) {
            return Err(Kept::Loaded);
        }
        self.grid.resize(left, None);
        self.sync_views();
        if let Some(old) = old
            && self.add_stack(Stuff::Backpack(old), old.material(), 1) == 0
        {
            return Err(Kept::Full);
        }
        self.sync_views();
        Ok(self)
    }

    /// Puts on the backpack in slot `at` and returns it. A backpack already worn goes back into
    /// the pack. On a refusal the pack is left as it was.
    pub fn wear_backpack(&mut self, at: usize) -> Result<Bag, Kept> {
        self.ensure_grid();
        let Some(SlotEntry::Stack {
            stuff: Stuff::Backpack(bag),
            material,
            count,
        }) = self.grid.get(at).copied().flatten()
        else {
            return Err(Kept::Missing);
        };
        let mut staged = self.clone();
        staged.grid[at] = (count > 1).then_some(SlotEntry::Stack {
            stuff: Stuff::Backpack(bag),
            material,
            count: count - 1,
        });
        *self = staged.refit(Some(bag))?;
        Ok(bag)
    }

    /// Takes the worn backpack off into a free slot and returns it. It is refused while its rows
    /// hold items or no slot is free, and the pack is left as it was.
    pub fn take_off_backpack(&mut self) -> Result<Bag, Kept> {
        self.ensure_grid();
        let bag = self.backpack.ok_or(Kept::Missing)?;
        *self = self.clone().refit(None)?;
        Ok(bag)
    }
}
