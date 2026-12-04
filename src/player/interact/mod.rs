//! What a press does right now: one press does one thing, the thing the prompt names.
//!
//! Every system that acts on a press offers its action each frame it is possible, with the name of
//! what it would act on. Before the next frame's systems run, [`Interact::settle`] keeps the one
//! offer that comes first in [`Verb::ALL`]. The prompt line shows it, and a system that acts on the
//! right mouse button acts only when its own action is the one kept. So the button does what the
//! player read on the line, and nothing else. The right mouse button is the one use button, as in
//! Minecraft, see [`click`]; the left one held breaks what [`Verb::Stone`] names, and taking the
//! pilot seat and mending keep keys of their own.

mod aim;
mod click;
mod pick;
mod plugin;
mod sight;
mod tune;

#[cfg(test)]
mod tests_aim;
#[cfg(test)]
mod tests_click;
#[cfg(test)]
mod tests_door;

pub use aim::{Aimable, Aimed, fixture};
pub use click::{PRIMARY, SECONDARY, Secondary, hand};
pub use plugin::{Interacting, interacting};
pub use sight::{aiming, forget, target};

use bevy::prelude::*;

/// Number of actions that can be offered.
const VERBS: usize = 11;

/// An action a key does to what the robot looks at or stands by.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Verb {
    /// Pull a spear out of the animal or the ground it stands in.
    Pull,
    /// Cut a part off a carcass.
    Carve,
    /// Take a thing off the ground into the pack.
    Take,
    /// Open or close the door of the habitat of the home base.
    Door,
    /// Start or stop the repair station of the home base.
    Repair,
    /// Open a placed storage chest.
    Open,
    /// Take the seat of the landed ship.
    Board,
    /// Step out of the landed ship.
    Leave,
    /// Break a piece off a rock.
    Stone,
    /// Patch a damaged part of the robot.
    Mend,
    /// Move from the passenger seat of a ship to its empty pilot seat.
    Helm,
}

impl Verb {
    /// Every action, the one the prompt prefers first. The eight that share the right mouse
    /// button come first, so the one of them that is kept is also the one the line shows. Taking
    /// the pilot seat has a key of its own and comes last, so it keeps no other action from its key.
    pub const ALL: [Verb; VERBS] = [
        Verb::Pull,
        Verb::Carve,
        Verb::Take,
        Verb::Door,
        Verb::Repair,
        Verb::Open,
        Verb::Board,
        Verb::Leave,
        Verb::Stone,
        Verb::Mend,
        Verb::Helm,
    ];
}

/// One action a key would do now, and the name of what it would do it to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Offer {
    /// The action.
    pub verb: Verb,
    /// What it acts on, in lower case, or nothing to name.
    pub thing: &'static str,
    /// The mass of what it acts on, in grams, when the prompt says it.
    pub grams: Option<u32>,
    /// How deep the ground it acts on is dug, in centimetres, when the prompt says it.
    pub down: Option<u32>,
}

impl Offer {
    /// Returns the mass of what the action acts on as the prompt says it after its name, such as
    /// " 1.2 kg", or nothing when it has none.
    pub fn weight(&self) -> String {
        let mass = |grams: u32| format!(" {}", crate::ui::units::mass(f64::from(grams) / 1e3));
        self.grams.map_or(String::new(), mass)
    }
}

/// The actions offered this frame and the one kept from the last frame.
#[derive(Resource, Debug, Default, Clone, PartialEq, Eq)]
pub struct Interact {
    /// The offer of each action possible this frame, by the number of its verb.
    offers: [Option<Offer>; VERBS],
    /// The action the prompt shows and the right mouse button does this frame.
    chosen: Option<Offer>,
    /// True on the frame the right mouse button went down to do the chosen action.
    used: bool,
    /// The offer to break, chop or dig made last frame, whatever the prompt shows first: what the
    /// left mouse button held breaks.
    dig: Option<Offer>,
}

impl Interact {
    /// Says that `verb` is possible right now on `thing`.
    pub fn offer(&mut self, verb: Verb, thing: &'static str) {
        self.weighed(verb, thing, None);
    }

    /// Says that `verb` is possible right now on `thing`, which weighs `grams`.
    pub fn weighed(&mut self, verb: Verb, thing: &'static str, grams: Option<u32>) {
        let down = None;
        self.offers[verb as usize] = Some(Offer {
            verb,
            thing,
            grams,
            down,
        });
    }

    /// Says that `verb` is possible right now on the ground `thing`, dug `down` centimetres deep.
    pub fn dug(&mut self, verb: Verb, thing: &'static str, down: Option<u32>) {
        let grams = None;
        self.offers[verb as usize] = Some(Offer {
            verb,
            thing,
            grams,
            down,
        });
    }

    /// Returns the action the prompt shows this frame.
    pub fn chosen(&self) -> Option<Offer> {
        self.chosen
    }

    /// Returns true when `verb` is the action the prompt shows this frame: the only action of
    /// the right mouse button that may act on a press.
    pub fn is(&self, verb: Verb) -> bool {
        self.chosen.is_some_and(|offer| offer.verb == verb)
    }

    /// Returns true on the frame the right mouse button goes down while `verb`, an action it
    /// does, is the action the prompt shows. No key of the keyboard does it.
    pub fn pressed(&self, verb: Verb) -> bool {
        self.is(verb) && self.used && verb.clicks()
    }

    /// Keeps the first offer as the chosen action and the offer to break as what the left mouse
    /// button breaks, and forgets the offers. Returns false when nothing changed.
    pub fn settle(&mut self) -> bool {
        let next = Verb::ALL
            .into_iter()
            .find_map(|verb| self.offers[verb as usize]);
        let dig = self.offers[Verb::Stone as usize];
        let idle = self.offers.iter().all(Option::is_none);
        if next == self.chosen && dig == self.dig && idle {
            return false;
        }
        (self.chosen, self.dig) = (next, dig);
        self.offers = [None; VERBS];
        true
    }
}
