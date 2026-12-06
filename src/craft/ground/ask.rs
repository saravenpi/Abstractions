//! The ground as the game holds it: alone it is the authority, in a session every drop and take is
//! an ask of the server, and the answers come back here.

use abstractions_net::ground::Placed;
use abstractions_net::wire::{Act, Lying};

use super::hand::{restore, stow, wanted};
use super::tune::CRUMB;
use super::{Ground, Shed, Thing, codec};
use crate::craft::pack::Pack;
use crate::sim::PlayerId;
use crate::ui::units::mass as weight;

/// The line when the thing asked for is gone.
pub const TAKEN: &str = "Already taken";

/// The line when the ground cannot take a thing put down.
pub const NO_ROOM: &str = "No room on the ground here";

impl Ground {
    /// Puts `lying`, the record of `thing`, down. Alone the pile takes it, or the thing goes back
    /// into `pack` and the line says why; in a session it is asked of the server under a new tag.
    pub fn put(&mut self, lying: Lying, thing: Thing, pack: &mut Pack) -> Option<&'static str> {
        if self.remote {
            self.tag = self.tag.wrapping_add(1).max(1);
            let tag = self.tag;
            self.asks.push(Act::Drop(Lying { tag, ..lying }));
            self.pending.push((tag, thing));
            return None;
        }
        match self.pile.lay(lying) {
            Placed::Refused => {
                restore(pack, thing);
                Some(NO_ROOM)
            }
            Placed::Laid(_) | Placed::Joined(_) => None,
        }
    }

    /// Takes the thing `id` into `pack`, as much as `room` kilograms allow, what does not fit into
    /// `shed`. In a session it asks the server, once until it answers. Else the line why not.
    pub fn reach(
        &mut self,
        id: u64,
        room: f32,
        (pack, shed): (&mut Pack, &mut Shed),
    ) -> Result<(), String> {
        let lying = self.pile.get(id).ok_or_else(|| TAKEN.to_string())?;
        let name = codec::thing(lying).map_or("thing", |thing| codec::word(&thing));
        let mass = wanted(lying, room, name)?;
        if self.remote {
            if self.asked.is_none() {
                self.asks.push(Act::Take { id, mass });
                self.asked = Some(id);
            }
            return Ok(());
        }
        let took = self.pile.take(id, mass).ok_or_else(|| TAKEN.to_string())?;
        self.granted(&took.got, room, (pack, shed))
            .map_or(Ok(()), Err)
    }

    /// Takes `mass` kilograms of the heap `id` for the hold of a ship. Alone it is taken at once and
    /// returned; in a session it is asked of the server, once until it answers, and what the server
    /// grants waits in [`Ground::hauled`].
    pub fn haul(&mut self, id: u64, mass: f32) -> Option<Lying> {
        if !self.remote {
            return self.pile.take(id, mass).map(|took| took.got);
        }
        if self.asked.is_none() {
            self.asks.push(Act::Take { id, mass });
            (self.asked, self.hauling) = (Some(id), Some(id));
        }
        None
    }

    /// Puts what was granted, `got`, into `pack` within `room` kilograms, the rest into `shed` to
    /// lie at the robot's feet again, and returns the line that says why when there was a rest. What
    /// was granted for the hold of the ship waits in [`Ground::hauled`] instead.
    pub fn granted(
        &mut self,
        got: &Lying,
        room: f32,
        (pack, shed): (&mut Pack, &mut Shed),
    ) -> Option<String> {
        self.asked = None;
        if self.hauling.take_if(|id| *id == got.id).is_some() {
            self.hauled.push(got.clone());
            return None;
        }
        let thing = codec::thing(got)?;
        if !stow(thing, room, pack, shed) {
            return None;
        }
        let free = weight(f64::from(room));
        Some(match got.mass > room + CRUMB {
            true => format!("Too heavy: room for {free}. The rest lies at your feet"),
            false => "Pack full: no slot left. The rest lies at your feet".to_string(),
        })
    }

    /// Gives the drop of `tag`, which the server could not take, back to `pack`, and returns the
    /// line that says so.
    pub fn kept(&mut self, tag: u32, pack: &mut Pack) -> &'static str {
        if let Some(at) = self.pending.iter().position(|(held, _)| *held == tag) {
            restore(pack, self.pending.remove(at).1);
        }
        NO_ROOM
    }

    /// Forgets the thing `id`, which another player took first, and returns the line that says so.
    pub fn denied(&mut self, id: u64) -> &'static str {
        (self.asked, self.hauling) = (None, None);
        self.pile.forget(id);
        TAKEN
    }

    /// Keeps `lying` as the server says it lies, and forgets the drop of this player, `you`, that it
    /// answers, or the take of it, which the server answers so when it was asked too early.
    pub fn heard(&mut self, lying: Lying, you: Option<PlayerId>) {
        if self.asked == Some(lying.id) {
            (self.asked, self.hauling) = (None, None);
        }
        if lying.tag != 0 && you == Some(lying.by) {
            self.pending.retain(|(tag, _)| *tag != lying.tag);
        }
        self.pile.told(lying);
    }

    /// Keeps the ground alone again: the drops the server never answered come back to `pack`.
    pub fn release(&mut self, pack: &mut Pack) {
        for (_, thing) in std::mem::take(&mut self.pending) {
            restore(pack, thing);
        }
        (self.remote, self.asked, self.hauling) = (false, None, None);
        self.asks.clear();
    }
}
