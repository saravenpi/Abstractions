//! Carrying part of one slot onto another, as the pointer does: put down on an empty slot, merge
//! into a stack of the same stuff up to its limit, or swap with something else when the whole
//! slot is carried. Nothing is ever lost: what does not fit stays where it was.

use super::Pack;
use super::slot::SlotEntry;

/// What a carry did.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Carried {
    /// Nothing moved: the two slots do not take each other.
    Nothing,
    /// This many units went from one slot to the other.
    Moved(u16),
    /// The two slots traded places.
    Swapped,
}

impl SlotEntry {
    /// Returns how many units the slot holds: the count of a stack, one of anything else.
    pub fn units(&self) -> u16 {
        match *self {
            SlotEntry::Stack { count, .. } => count,
            _ => 1,
        }
    }

    /// Returns `count` units of this slot, or nothing for none. A tool, a gun or armor does not
    /// split: any count gives the whole.
    pub fn part(&self, count: u16) -> Option<SlotEntry> {
        match *self {
            _ if count == 0 => None,
            SlotEntry::Stack {
                stuff, material, ..
            } => Some(SlotEntry::Stack {
                stuff,
                material,
                count,
            }),
            other => Some(other),
        }
    }

    /// Returns how many more units of `self` the slot `there` takes when it holds a stack of the
    /// same stuff, or nothing when it holds anything else.
    fn room_on(&self, there: &SlotEntry) -> Option<u16> {
        match (*self, *there) {
            (
                SlotEntry::Stack { stuff: a, .. },
                SlotEntry::Stack {
                    stuff: b, count, ..
                },
            ) if a == b => Some(b.stack().saturating_sub(count)),
            _ => None,
        }
    }
}

impl Pack {
    /// Carries `count` units of slot `from` onto slot `to`: all of them onto an empty slot, as
    /// many as fit onto a stack of the same stuff, and a swap with anything else when `count`
    /// is the whole slot. A part of a stack onto something else, or anything onto a full stack
    /// of its own stuff, moves nothing.
    pub fn carry(&mut self, from: usize, to: usize, count: u16) -> Carried {
        self.ensure_grid();
        let room = self.capacity();
        if from == to || from >= room || to >= room {
            return Carried::Nothing;
        }
        let Some(entry) = self.grid[from] else {
            return Carried::Nothing;
        };
        let whole = entry.units();
        let count = count.min(whole);
        let done = match self.grid[to] {
            None => self.shift(entry, (from, to), count),
            Some(there) => match entry.room_on(&there) {
                Some(room) => {
                    let moved = count.min(room);
                    self.grid[to] = there.part(there.units() + moved);
                    self.shift(entry, (from, from), moved)
                }
                None if count == whole => {
                    self.grid.swap(from, to);
                    Carried::Swapped
                }
                None => Carried::Nothing,
            },
        };
        self.sync_views();
        done
    }

    /// Takes `count` units of `entry` out of slot `from` and, unless `to` is `from`, puts them in
    /// the empty slot `to`.
    fn shift(&mut self, entry: SlotEntry, (from, to): (usize, usize), count: u16) -> Carried {
        if count == 0 {
            return Carried::Nothing;
        }
        if from != to {
            self.grid[to] = entry.part(count);
        }
        self.grid[from] = entry.part(entry.units() - count);
        Carried::Moved(count)
    }
}
