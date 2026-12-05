//! The deeds of the screen, one place for the keys and the pointer: choosing a row, holding,
//! slotting and dressing a tool, and putting a tool or a stack of the pack down on the ground.
//! Making a recipe is in `deeds_grid`.

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;

use super::Workshop;
use super::bench::{Bench, Pane};
use super::click::Press;
use super::drag::Over;
use super::here::Here;
use super::lines::{Line, What, lines};
use crate::craft::ground::{Shed, shed_item, shed_stack};
use crate::craft::pack::{Pack, SlotEntry};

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
}

impl Deed<'_> {
    /// Returns the rows of the pack, in the order the pane shows them.
    pub fn lines(&self) -> Vec<Line> {
        lines(&self.pack, &self.here.place(), self.here.life())
    }

    /// Returns what the cursor of the pack stands on.
    fn selected(&self) -> Option<What> {
        self.lines().get(self.bench.cursor).map(|line| line.what)
    }

    /// Runs `press`, or says why it cannot be done here: see [`Deed::barred`].
    pub fn press(&mut self, press: Press) {
        if let Some(why) = self.barred(press) {
            self.bench.note = why.to_string();
            return;
        }
        match press {
            Press::Pane(pane) => self.open_pane(pane),
            Press::SortPack => self.sort_pack(),
            Press::Category(cat) => self.pick_category(cat),
            Press::Recipe(idx) => self.bench.recipe_idx = idx,
            Press::CraftBatch(n) => self.craft_batch(n),
            Press::CycleMineral => self.cycle_mineral(),
            Press::Goto(id) => self.go_to(id),
            Press::Track => self.track(),
            Press::Hold => self.hold(),
            Press::Dress => self.dress(),
            Press::Drop => self.drop_selected(),
            Press::Slot(slot) => self.slot(slot),
            Press::Close => self.next.set(Workshop::Closed),
        }
    }

    /// Puts the selected tool in the held slot.
    fn hold(&mut self) {
        if let Some(What::Item(id)) = self.selected() {
            let held = self.pack.bar.held;
            self.pack.put_bar(held, id);
        }
    }

    /// Dresses the edge of the tool of the chosen slot, or of the selected row when no slot is
    /// chosen, for one unit of the mineral of its head, and says what it did or why it did nothing.
    fn dress(&mut self) {
        let tool = match self.bench.selected_slot {
            Some(at) => match self.pack.grid.get(at) {
                Some(Some(SlotEntry::Tool(id))) => Some(*id),
                _ => None,
            },
            None => match self.selected() {
                Some(What::Item(id)) => Some(id),
                _ => None,
            },
        };
        let place = self.here.place();
        let done = match tool {
            Some(id) => self.pack.dress(id, &place),
            None => Err("Choose a tool to dress its edge.".to_string()),
        };
        let (Ok(said) | Err(said)) = done;
        self.bench.note = said;
    }

    /// Puts the selected tool, or one of the selected stack, down on the ground, the whole stack
    /// with Ctrl held, and keeps the cursor on the list. Nothing is lost: a tool lies on the ground
    /// until it is taken back.
    fn drop_selected(&mut self) {
        let whole = self.keys.any_pressed(crate::craft::ground::WHOLE);
        if self.drop_grid_or_row(whole) {
            return;
        }
        match self.selected() {
            Some(What::Item(id)) => shed_item(&mut self.pack, &mut self.shed, id),
            Some(What::Stack(at)) => {
                let share = [0.0, 1.0][usize::from(whole)];
                shed_stack(&mut self.pack, &mut self.shed, at, share);
            }
            None => return,
        }
        let last = self.lines().len().saturating_sub(1);
        self.bench.cursor = self.bench.cursor.min(last);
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
