//! Pouring one pack into another: the gear of a destroyed robot goes into its cache this way, and
//! comes back out of it. Tools, firearms, armour, worn armour, the worn backpack and stacks all
//! move; what finds no slot stays in the pack it came from, so nothing is ever lost on the way.

use super::Pack;
use super::slot::{COLUMNS, SlotEntry, TOTAL_SLOTS};
use crate::craft::matter::{Bag, Stuff};

impl Pack {
    /// Returns the id of the next thing this pack takes in.
    fn mint(&mut self) -> u32 {
        let id = self.next;
        self.next = self.next.wrapping_add(1);
        id
    }

    /// Takes the tool, firearm or armour piece `entry` names out of `from` and into the lists of
    /// this pack under a fresh id, and returns the entry that names it here. A stack, or an entry
    /// `from` has nothing for, gives none.
    fn adopt(&mut self, from: &mut Pack, entry: SlotEntry) -> Option<SlotEntry> {
        let id = self.mint();
        match entry {
            SlotEntry::Tool(old) => {
                let at = from.items.iter().position(|item| item.id == old)?;
                let mut item = from.items.remove(at);
                item.id = id;
                self.items.push(item);
                Some(SlotEntry::Tool(id))
            }
            SlotEntry::Gun(old) => {
                let at = from.guns.iter().position(|gun| gun.id == old)?;
                let mut gun = from.guns.remove(at);
                gun.id = id;
                self.guns.push(gun);
                Some(SlotEntry::Gun(id))
            }
            SlotEntry::Armor(old) => {
                let at = from.armors.iter().position(|armor| armor.id == old)?;
                let mut armor = from.armors.remove(at);
                armor.id = id;
                self.armors.push(armor);
                Some(SlotEntry::Armor(id))
            }
            SlotEntry::Stack { .. } => None,
        }
    }

    /// Moves what slot `at` of `from` holds into this pack: as much of a stack as fits, or a tool,
    /// a firearm or an armour piece into the first free slot. Returns true when anything moved.
    fn draw(&mut self, from: &mut Pack, at: usize) -> bool {
        let held = from.grid[at];
        match held {
            None => false,
            Some(SlotEntry::Stack {
                stuff,
                material,
                count,
            }) => {
                let moved = self.add_stack(stuff, material, count);
                from.grid[at] = (moved < count).then_some(SlotEntry::Stack {
                    stuff,
                    material,
                    count: count - moved,
                });
                moved > 0
            }
            Some(entry) => {
                let Some(free) = self.grid.iter().position(Option::is_none) else {
                    return false;
                };
                from.grid[at] = None;
                self.grid[free] = self.adopt(from, entry);
                true
            }
        }
    }

    /// Moves the armour `from` wears onto this pack: worn where nothing is worn yet, else into a
    /// free slot, else left on `from`. Returns how many pieces moved.
    fn dress(&mut self, from: &mut Pack) -> usize {
        let mut moved = 0;
        for slot in 0..from.equipped.len() {
            let free = self.grid.iter().position(Option::is_none);
            let stuck = self.equipped[slot].is_some() && free.is_none();
            let Some(old) = from.equipped[slot].filter(|_| !stuck) else {
                continue;
            };
            from.equipped[slot] = None;
            let Some(SlotEntry::Armor(id)) = self.adopt(from, SlotEntry::Armor(old)) else {
                continue;
            };
            match free.filter(|_| self.equipped[slot].is_some()) {
                Some(free) => self.grid[free] = Some(SlotEntry::Armor(id)),
                None => self.equipped[slot] = Some(id),
            }
            moved += 1;
        }
        moved
    }

    /// Hands the backpack `from` still wears over as an item, once its rows are empty and this
    /// pack has a slot for it. Returns true when it moved.
    fn shed(&mut self, from: &mut Pack) -> bool {
        let Some(bag) = from.backpack else {
            return false;
        };
        let loaded = from.grid.iter().skip(TOTAL_SLOTS).any(Option::is_some);
        if loaded || self.add_stack(Stuff::Backpack(bag), bag.material(), 1) == 0 {
            return false;
        }
        from.backpack = None;
        true
    }

    /// Drops the empty rows past those the worn backpack gives and those still in use.
    fn trim(&mut self) {
        let used = self.grid.iter().rposition(Option::is_some);
        let rows = used.map_or(0, |last| {
            (last + 1).saturating_sub(TOTAL_SLOTS).div_ceil(COLUMNS)
        });
        let worn = self.backpack.map_or(0, Bag::rows);
        self.grid.truncate(TOTAL_SLOTS + rows.max(worn) * COLUMNS);
    }

    /// Pours everything `from` carries into this pack and returns how many things moved. A pack
    /// that wears no backpack puts on the one `from` wears first, so its rows take what follows;
    /// then the worn armour, then every slot in order, a tool of `from` that no slot named
    /// included. What finds no room stays in `from`. The
    /// tools that are out, the recipe book and the kit mark stay where they are.
    pub fn pour(&mut self, from: &mut Pack) -> usize {
        self.ensure_grid();
        from.ensure_grid();
        from.seat();
        let mut moved = 0;
        if self.backpack.is_none() && from.backpack.is_some() {
            self.backpack = from.backpack.take();
            self.grow();
            moved += 1;
        }
        moved += self.dress(from);
        for at in 0..from.grid.len() {
            moved += usize::from(self.draw(from, at));
        }
        moved += usize::from(self.shed(from));
        from.trim();
        self.sync_views();
        from.sync_views();
        moved
    }

    /// Returns true for a pack that carries nothing: no tool, firearm, armour, stack or backpack.
    pub fn bare(&self) -> bool {
        let lists = self.items.is_empty() && self.guns.is_empty() && self.armors.is_empty();
        lists && self.backpack.is_none() && self.grid.iter().all(Option::is_none)
    }
}
