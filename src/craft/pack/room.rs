//! How many slots the pack has: the one number the screens read to draw its grid.

use super::Pack;
use super::slot::BAR_SLOTS;

impl Pack {
    /// Returns how many storage slots the pack has behind the hotbar. The screens draw this many
    /// cells, so a pack that grows shows its new rows with no change to them.
    pub fn capacity(&self) -> usize {
        self.grid.len().saturating_sub(BAR_SLOTS)
    }
}
