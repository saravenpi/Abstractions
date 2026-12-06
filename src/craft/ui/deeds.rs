//! The deeds of the screen, one place for the keys and the pointer: choosing a slot, holding it,
//! sending it across, dressing a tool, and putting what a slot holds down on the ground. Making
//! a recipe is in `deeds_grid`.

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;

use super::Workshop;
use super::bench::{Bench, Pane};
use super::click::Press;
use super::drag::{Over, Spot};
use super::here::Here;
use super::stock::{Entry, entries};
use crate::craft::chest::ChestWorld;
use crate::craft::chest::hold::Holds;
use crate::craft::ground::Shed;
use crate::craft::pack::{Pack, SLOTS, SlotEntry};

/// What a deed reads and changes: the pack, the bench, the world underfoot and the screen state.
#[derive(SystemParam)]
pub struct Deed<'w> {
    /// The pack.
    pub pack: ResMut<'w, Pack>,
    /// The state of the screen.
    pub bench: ResMut<'w, Bench>,
    /// The world underfoot.
    pub here: Here<'w>,
    /// Where the screen goes next.
    next: ResMut<'w, NextState<Workshop>>,
    /// What the pack lets go of, to be put down on the ground.
    pub(super) shed: ResMut<'w, Shed>,
    /// The keys held, for Shift.
    pub(super) keys: Res<'w, ButtonInput<KeyCode>>,
    /// The cell under the pointer, where the pack screen tracks it.
    pub(super) over: Option<Res<'w, Over>>,
    /// The chests of the world, the hold of the ship among them, where fittings are built.
    pub(super) chests: Option<ResMut<'w, ChestWorld>>,
    /// Which hold stands at the base.
    pub(super) holds: Option<Res<'w, Holds>>,
}

impl Deed<'_> {
    /// Returns the rows of the list of the pack, narrowed as the list shows them.
    pub fn entries(&self) -> Vec<Entry> {
        let place = self.here.place();
        let narrow = (self.bench.group, self.bench.pack_search.as_str());
        entries(&self.pack, (&place, self.here.life()), narrow)
    }

    /// Runs `press`, or says why it cannot be done here: see [`Deed::barred`].
    pub fn press(&mut self, press: Press) {
        if let Some(why) = self.barred(press) {
            self.bench.note = why.to_string();
            return;
        }
        if self.press_pack(press) {
            return;
        }
        match press {
            Press::Pane(pane) => self.open_pane(pane),
            Press::Category(cat) => self.pick_category(cat),
            Press::Recipe(idx) => self.bench.recipe_idx = idx,
            Press::CraftBatch(n) => self.craft_batch(n),
            Press::CycleMineral => self.cycle_mineral(),
            Press::Goto(id) => self.go_to(id),
            Press::Track => self.track(),
            Press::Slot(slot) => self.slot(slot),
            Press::Close => self.next.set(Workshop::Closed),
            _ => {}
        }
    }

    /// Runs `press` when it is one of the Pack tab, and returns whether it was.
    fn press_pack(&mut self, press: Press) -> bool {
        match press {
            Press::Group(group) => {
                self.bench.group = group;
                let chosen = self.bench.selected_slot;
                if !self.entries().iter().any(|entry| Some(entry.at) == chosen) {
                    self.bench.selected_slot = None;
                }
            }
            Press::Pick(at) => self.bench.selected_slot = Some(at),
            Press::Send => self.send_chosen(),
            Press::SortPack => self.sort_pack(),
            Press::Hold => self.hold(),
            Press::Dress => self.dress(),
            Press::Drop => self.drop_chosen(false),
            Press::DropAll => self.drop_chosen(true),
            _ => return false,
        }
        true
    }

    /// Returns the chosen slot of the pack while it holds something.
    pub(super) fn chosen_slot(&self) -> Option<usize> {
        let at = self.bench.selected_slot?;
        (self.units(Spot::Pack(at)) > 0).then_some(at)
    }

    /// Holds what the chosen slot holds: a hotbar slot becomes the held one, and a slot of the
    /// pack trades places with the held slot of the hotbar.
    fn hold(&mut self) {
        let Some(at) = self.chosen_slot() else {
            return;
        };
        let mut slot = at;
        if at >= SLOTS {
            slot = self.pack.bar.held;
            self.bench.held = None;
            self.pack.swap_slots(at, slot);
            self.bench.selected_slot = Some(slot);
        }
        self.pack.bar.select(slot);
    }

    /// Dresses the edge of the tool of the chosen slot, for one unit of the mineral of its head,
    /// and says what it did or why it did nothing.
    fn dress(&mut self) {
        let tool = match self.chosen_slot().and_then(|at| self.pack.grid[at]) {
            Some(SlotEntry::Tool(id)) => Some(id),
            _ => None,
        };
        let place = self.here.place();
        let done = match tool {
            Some(id) => self.pack.dress(id, &place),
            None => Err("Choose a tool to dress its edge.".to_string()),
        };
        let (Ok(said) | Err(said)) = done;
        self.bench.note = said;
    }

    /// Puts one of the chosen slot down on the ground, the whole of it when `whole` or with Ctrl
    /// held. Nothing is lost: it lies on the ground until it is taken back.
    fn drop_chosen(&mut self, whole: bool) {
        let whole = whole || self.keys.any_pressed(crate::craft::ground::WHOLE);
        self.drop_grid_or_row(whole);
    }

    /// Runs the number key of hotbar slot `slot`. On the pack it sends the item under the pointer
    /// or the chosen slot there, and holds that slot when there is none. On the other tabs it
    /// holds the slot.
    fn slot(&mut self, slot: usize) {
        if self.bench.pane == Pane::Pack && self.send_to_bar(slot) {
            return;
        }
        self.pack.bar.select(slot);
    }
}
