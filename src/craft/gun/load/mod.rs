//! Loads: the kind of round a gun fires besides its plain one. Each kind trades flesh damage for
//! something else, by the tissue it strikes ([`tissue`]): a piercing round goes through shell and
//! bone and through a small animal, an explosive one bursts where it stops, poison and fire drain a
//! living body over time, sleep slows and calms it, shock stops it for a moment. Every kind is its
//! own item in the pack, made from parts of animals, wood and stones ([`crate::craft::build`]).
//!
//! The variety follows Monster Hunter's status ammo, Horizon's elemental arrows crafted from the
//! parts of machines, the penetration classes of Escape from Tarkov and the special ammo of Hunt:
//! Showdown, where no round is best at everything
//! (https://escapefromtarkov.fandom.com/wiki/Ballistics, https://huntshowdown.fandom.com/wiki/Ammunition).

mod look;
pub mod tissue;
pub mod tune;

#[cfg(test)]
mod tests;
#[cfg(test)]
mod tests_tissue;

use serde::{Deserialize, Serialize};

use super::{Ammo, GunKind, KINDS};
use tune::STACKS;

/// The kind of round loaded in a gun. New kinds go at the end: saves and the wire keep the order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub enum Load {
    /// The plain round of the gun: a mineral bullet, a crystal cell, a brimstone shell, a stick.
    #[default]
    Plain,
    /// A hard tip that goes through shell, bone and small bodies, and tears less flesh.
    Piercing,
    /// A charge that bursts where the round stops.
    Explosive,
    /// Venom that drains a living body over time.
    Poison,
    /// Burning oil and resin that drain a body fast.
    Fire,
    /// A sedative that slows and calms.
    Sleep,
    /// A charged crystal that stops a body for a moment.
    Shock,
}

/// Every load, in wire order.
pub const LOADS: [Load; 7] = [
    Load::Plain,
    Load::Piercing,
    Load::Explosive,
    Load::Poison,
    Load::Fire,
    Load::Sleep,
    Load::Shock,
];

/// The names of the rounds of each load, by ammo in [`Ammo`] order then by load in [`LOADS`]
/// order. A load a gun of that ammo cannot fire has an empty name.
const NAMES: [[&str; 7]; 4] = [
    [
        "bullet",
        "piercing bullet",
        "explosive bullet",
        "poison bullet",
        "fire bullet",
        "sleep bullet",
        "shock bullet",
    ],
    ["cell", "", "", "", "", "", "shock cell"],
    [
        "shell",
        "",
        "",
        "poison shell",
        "fire shell",
        "",
        "shock shell",
    ],
    [
        "arrow",
        "piercing arrow",
        "explosive arrow",
        "poison arrow",
        "fire arrow",
        "sleep arrow",
        "shock arrow",
    ],
];

impl Load {
    /// Returns the plain word the load is called by in the hud.
    pub fn word(self) -> &'static str {
        match self {
            Load::Plain => "plain",
            Load::Piercing => "piercing",
            Load::Explosive => "explosive",
            Load::Poison => "poison",
            Load::Fire => "fire",
            Load::Sleep => "sleep",
            Load::Shock => "shock",
        }
    }

    /// Returns the number of the load on the wire: its place in [`LOADS`].
    pub fn code(self) -> u8 {
        self as u8
    }

    /// Returns the load numbered `code`, the plain one for a number it has none for.
    pub fn of_code(code: u8) -> Load {
        LOADS.get(usize::from(code)).copied().unwrap_or(Load::Plain)
    }

    /// Returns how many rounds of this load one slot of the pack holds.
    pub fn stack(self) -> u16 {
        STACKS[self as usize]
    }

    /// Returns true when the load leaves an ailment in what it strikes.
    pub fn ails(self) -> bool {
        matches!(self, Load::Poison | Load::Fire | Load::Sleep | Load::Shock)
    }
}

/// What each load does, in [`LOADS`] order, as the slot inspector says it.
const DOES: [&str; 7] = [
    "A plain round",
    "Goes through shell, bone and small animals, with less flesh damage",
    "Bursts where it stops and hurts everything near, you too",
    "Drains a living body, but nothing of shell, crystal or robots",
    "Burns fast, best on resin and fibre",
    "Slows an animal and calms it",
    "Stops an animal for a moment, best on wet bodies",
];

/// Returns what a round of `load` for `ammo` does and the guns that fire it, in plain words.
pub fn round_hint(ammo: Ammo, load: Load) -> String {
    let fired = |kind: &&GunKind| kind.stats().ammo == ammo && fits(**kind, load);
    let guns: Vec<&str> = KINDS.iter().filter(fired).map(|kind| kind.word()).collect();
    format!(
        "{}. Fired by the {}",
        DOES[load as usize],
        guns.join(" and the ")
    )
}

/// Returns the name of a round of `load` for a gun of `ammo`.
pub fn round_name(ammo: Ammo, load: Load) -> &'static str {
    NAMES[ammo as usize][load as usize]
}

/// Returns true when a gun of `kind` fires rounds of `load`: every gun its plain round, bullets
/// and arrows every load but a shotgun no explosive (each of its pellets would burst), shells
/// poison, fire and shock, cells shock.
pub fn fits(kind: GunKind, load: Load) -> bool {
    let ammo = kind.stats().ammo;
    let named = !round_name(ammo, load).is_empty();
    named && !(kind == GunKind::Shotgun && load == Load::Explosive)
}
