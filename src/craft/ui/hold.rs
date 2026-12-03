//! Holding an item on the pointer on the pack screen, as survival games do: a click picks the
//! item of a slot up, the next click puts it down, merges it into a stack of its kind or swaps it
//! with what lies there, and the right button picks up half or puts down one. The item stays in
//! its slot until it is put down, so letting go returns it: Escape, a click away from the cells
//! and closing the screen never lose it. Shift and the number keys are in `send`.

use super::bench::Held;
use super::deeds::Deed;
use super::drag::Spot;
use crate::craft::pack::Carried;

/// What the note line says while the pointer holds an item.
pub const HOLDING: &str = "Click a slot to put it down.";

/// What the note line says when a slot takes none of what the pointer holds.
pub const BLOCKED: &str = "That slot takes none of it: try an empty slot or a stack of its kind.";

impl Deed<'_> {
    /// Runs a click of the left or the `right` button on `at`: with Shift it sends the item
    /// across, with nothing held it picks up, and with an item held it puts it down. The note
    /// line says how to put down while the pointer holds an item.
    pub fn point(&mut self, at: Spot, right: bool) {
        let shift = self.shifted() && !right;
        match self.holding() {
            _ if shift => self.send(at),
            Some(held) if right => self.put(held, at, 1),
            Some(held) => self.put(held, at, held.count),
            None => self.lift(at, right),
        }
        if shift {
            self.bench.held = None;
        }
        self.say_held();
    }

    /// Says on the note line how to put down while the pointer holds an item, keeps a refusal
    /// in view, and clears the line once nothing is held.
    pub(super) fn say_held(&mut self) {
        let held = self.bench.held.is_some();
        let note = &mut self.bench.note;
        match held {
            true if *note != BLOCKED => *note = HOLDING.to_string(),
            false if *note == HOLDING => note.clear(),
            _ => {}
        }
    }

    /// Returns what the pointer holds, true to the pack as it is now: nothing once its spot is
    /// empty, and never more than the spot holds.
    pub(super) fn holding(&mut self) -> Option<Held> {
        let held = self.bench.held?;
        let has = self.units(held.from);
        let count = held.count.min(has);
        let kept = (has > 0).then_some(Held { count, ..held });
        if kept != self.bench.held {
            self.bench.held = kept;
        }
        kept
    }

    /// Returns how many units lie in the spot `at`: one for a worn piece, none in a chest.
    pub(super) fn units(&self, at: Spot) -> u16 {
        match at {
            Spot::Pack(i) => self
                .pack
                .grid
                .get(i)
                .copied()
                .flatten()
                .map_or(0, |e| e.units()),
            Spot::Armor(slot) => u16::from(self.pack.equipped_armor(slot).is_some()),
            Spot::Back => u16::from(self.pack.backpack.is_some()),
            Spot::Chest(_) => 0,
        }
    }

    /// Picks up what lies in `at`: all of it, or half of a stack rounded up with the `right`
    /// button. A slot of the pack picked up is the chosen one, so its details show. An empty spot
    /// picks up nothing.
    pub(super) fn lift(&mut self, at: Spot, right: bool) {
        let has = self.units(at);
        let count = [has, has.div_ceil(2)][usize::from(right)];
        self.bench.held = (has > 0).then_some(Held { from: at, count });
        if let (Spot::Pack(i), true) = (at, has > 0) {
            self.bench.selected_slot = Some(i);
        }
    }

    /// Puts `count` of what `held` holds down on `to`. On its own spot it puts that many back.
    /// Between two slots of the pack it runs [`Deed::shuffle`]. Onto or off the doll and the
    /// back it runs [`Deed::fit`].
    pub(super) fn put(&mut self, held: Held, to: Spot, count: u16) {
        match (held.from, to) {
            (from, to) if from == to => self.bench.held = less(held, count),
            (Spot::Pack(from), Spot::Pack(at)) => {
                self.bench.held = self.shuffle(held, (from, at), count);
                self.bench.selected_slot = Some(at);
            }
            (from, to) => {
                self.bench.held = None;
                self.fit(from, to);
            }
        }
    }

    /// Carries `count` of what `held` holds from slot `from` onto slot `to` of the pack: it
    /// moves, merges or swaps, and returns what the pointer holds after. After a swap it holds
    /// what lay there; when nothing moved it keeps its item and the note line says why.
    fn shuffle(&mut self, held: Held, (from, to): (usize, usize), count: u16) -> Option<Held> {
        match self.pack.carry(from, to, count) {
            Carried::Moved(moved) => less(held, moved),
            Carried::Swapped => Some(Held {
                count: self.units(held.from),
                ..held
            }),
            Carried::Nothing => {
                self.bench.note = BLOCKED.to_string();
                Some(held)
            }
        }
    }
}

/// Returns what the pointer holds once `count` of `held` went down: the rest, or nothing.
fn less(held: Held, count: u16) -> Option<Held> {
    let left = held.count.saturating_sub(count);
    (left > 0).then_some(Held {
        count: left,
        ..held
    })
}
