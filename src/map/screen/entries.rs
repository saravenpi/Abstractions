//! The list on the left of the map: what it holds at each level, in which order, which entry
//! is the selected one and where the arrows move the selection.
//!
//! A chart lists its bodies first, then where the player, home and the ship are, the pins and
//! the players. A surface has no bodies to list, so it starts with where things are.

use super::desk::Pick;
use crate::map::here::Here;

/// The heading of the bodies of a chart.
pub const PLACES: &str = "Places";

/// The heading of the player, home and the ship.
pub const HERE: &str = "Here";

/// The heading of the pins.
pub const PINS: &str = "Pins";

/// The heading of the players.
pub const PLAYERS: &str = "Players";

/// Why a group of the list is empty.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Why {
    /// No body of the level matches the search, or the level has none.
    NoPlace,
    /// No pin was dropped yet.
    NoPin,
    /// Nobody else is in the session.
    Alone,
}

/// One entry of the list.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Entry {
    /// The heading of the entries under it.
    Head(&'static str),
    /// The row of the board at this index: a body, a star or a galaxy.
    Row(usize),
    /// The player, home or the ship.
    Mark(Here),
    /// The pin at this index.
    Pin(usize),
    /// The player at this rank among the friends.
    Friend(usize),
    /// Why the group above is empty.
    Empty(Why),
}

/// What the list is made from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Counts {
    /// How many rows the board has, or nothing on a surface, which lists no body.
    pub rows: Option<usize>,
    /// How many pins are kept.
    pub pins: usize,
    /// How many other players are shown.
    pub friends: usize,
    /// True in a session, where the players are listed even when there is none.
    pub session: bool,
}

/// The three marks, in the order they are listed.
const MARKS: [Here; 3] = [Here::You, Here::Home, Here::Ship];

/// Returns the entries of the list for `counts`, top to bottom. Every empty group says why.
pub fn entries(counts: Counts) -> Vec<Entry> {
    let mut list = Vec::new();
    if let Some(rows) = counts.rows {
        list.push(Entry::Head(PLACES));
        list.extend((0..rows).map(Entry::Row));
        list.extend((rows == 0).then_some(Entry::Empty(Why::NoPlace)));
    }
    list.push(Entry::Head(HERE));
    list.extend(MARKS.map(Entry::Mark));
    list.push(Entry::Head(PINS));
    list.extend((0..counts.pins).map(Entry::Pin));
    list.extend((counts.pins == 0).then_some(Entry::Empty(Why::NoPin)));
    if counts.session || counts.friends > 0 {
        list.push(Entry::Head(PLAYERS));
        list.extend((0..counts.friends).map(Entry::Friend));
        list.extend((counts.friends == 0).then_some(Entry::Empty(Why::Alone)));
    }
    list
}

/// Returns the entry that `pick` selects, the cursor of the board being on the row `cursor`
/// and the selected pin being `pin`.
pub fn chosen(pick: Pick, cursor: usize, pin: Option<usize>) -> Option<Entry> {
    match pick {
        Pick::None => None,
        Pick::Row => Some(Entry::Row(cursor)),
        Pick::Pin => pin.map(Entry::Pin),
        Pick::Mark(here) => Some(Entry::Mark(here)),
        Pick::Friend(index) => Some(Entry::Friend(index)),
        Pick::Lane(_) => None,
    }
}

/// Returns true for an entry that can be selected.
pub fn selectable(entry: &Entry) -> bool {
    !matches!(entry, Entry::Head(_) | Entry::Empty(_))
}

/// Returns the entry the selection moves to from `now`, `by` entries down the list, headings
/// and empty notes skipped. With nothing selected it starts at the first entry going down and
/// at the last going up. It stops at both ends.
pub fn step(list: &[Entry], now: Option<Entry>, by: isize) -> Option<Entry> {
    let able: Vec<Entry> = list.iter().copied().filter(selectable).collect();
    let last = able.len().checked_sub(1)?;
    let at = now.and_then(|now| able.iter().position(|entry| *entry == now));
    let to = match at {
        Some(at) => at.saturating_add_signed(by).min(last),
        None => [0, last][usize::from(by < 0)],
    };
    Some(able[to])
}

#[cfg(test)]
#[path = "entries_tests.rs"]
mod tests;
