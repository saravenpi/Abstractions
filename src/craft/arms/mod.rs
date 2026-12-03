//! The weapon catalogue: every weapon a robot can make, as data. Each names its family (a hand
//! weapon's figure or a gun's chassis), the workshop recipe that makes it, its moveset for the
//! animation and the effect hints for the combat effects. Hand weapons are builds of the crafting
//! physics, so their mass, reach, swing and blow follow from their form, their head and the world;
//! guns carry their numbers on their chassis.
//!
//! Each family has a role the others do not fill, as each of the weapons of Dead Cells feels
//! distinct
//! (https://www.gamedeveloper.com/design/designing-each-of-the-50-weapons-in-i-dead-cells-i-to-feel-distinctive),
//! and each reads from its silhouette alone
//! (https://gameranx.com/features/id/5666/article/gdc-2012-the-art-of-diablo-iii/).

mod form;
mod hint;
mod moves;
mod moves_gun;
mod stats;
mod tier;
pub mod tune;

#[cfg(test)]
mod tests_catalogue;
#[cfg(test)]
mod tests_form;
#[cfg(test)]
mod tests_moves;

pub use form::{FORMS, Form, form_of};
pub use hint::{Hint, Muzzle, Trail};
pub use moves::{MOVESETS, Move, Moveset, move_id, moveset};
pub use stats::{Stats, hand, ranged};
pub use tier::{HEADS, Tier};

use crate::combat::Blow::{Blast, Blunt, Pierce, Shot, Slash};
use crate::combat::Weight::{Crushing, Heavy, Light};
use crate::craft::build::Figure;
use crate::craft::gun::GunKind;
use crate::craft::matter::Mineral;
use crate::craft::pack::Pack;
use hint::{gun, hand as held};

/// What a weapon is: a hand weapon of a figure, or a gun of a chassis.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Family {
    /// A hand weapon, swung, thrust or thrown.
    Hand(Figure),
    /// A gun or a bow.
    Ranged(GunKind),
}

/// One weapon of the catalogue.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Weapon {
    /// Its plain name.
    pub name: &'static str,
    /// Its family.
    pub family: Family,
    /// The id of the workshop recipe that makes it.
    pub recipe: &'static str,
    /// The animation family whose moves it plays: 1 knife, 2 sword, 3 greatsword, 4 spear, 5 axe,
    /// 6 hammer (the pickaxe too), 7 twin blades, 8 sidearm, 9 rifle, 10 shotgun, 11 beam,
    /// 12 launcher, 13 bow.
    pub moveset: u8,
    /// The id of its timing table in [`MOVESETS`].
    pub timing: u16,
    /// What it asks of the combat effects.
    pub hint: Hint,
}

/// Returns the catalogue entry `name` of `family`, made by `recipe`, playing the animation family
/// `moveset` on the timing table `timing`, with the effect `hint`.
const fn arm(
    name: &'static str,
    family: Family,
    recipe: &'static str,
    (moveset, timing): (u8, u16),
    hint: Hint,
) -> Weapon {
    Weapon {
        name,
        family,
        recipe,
        moveset,
        timing,
        hint,
    }
}

/// Every weapon: ten hand weapons and the pickaxe, then seven guns.
pub const WEAPONS: [Weapon; 18] = [
    arm(
        "Knife",
        Family::Hand(Figure::Knife),
        "knife",
        (1, 1),
        held(Slash, [Light, Light], Trail::Thin),
    ),
    arm(
        "Sword",
        Family::Hand(Figure::Blade),
        "sword",
        (2, 2),
        held(Slash, [Light, Heavy], Trail::Thin),
    ),
    arm(
        "Greatsword",
        Family::Hand(Figure::Greatsword),
        "greatsword",
        (3, 3),
        held(Slash, [Heavy, Crushing], Trail::Broad),
    ),
    arm(
        "Glaive",
        Family::Hand(Figure::Glaive),
        "glaive",
        (3, 4),
        held(Slash, [Heavy, Heavy], Trail::Broad),
    ),
    arm(
        "Axe",
        Family::Hand(Figure::Axe),
        "axe",
        (5, 5),
        held(Slash, [Heavy, Crushing], Trail::Broad),
    ),
    arm(
        "Spear",
        Family::Hand(Figure::Spear),
        "spear",
        (4, 6),
        held(Pierce, [Light, Heavy], Trail::None),
    ),
    arm(
        "Javelin",
        Family::Hand(Figure::Javelin),
        "javelin",
        (4, 7),
        held(Pierce, [Light, Heavy], Trail::None),
    ),
    arm(
        "Hammer",
        Family::Hand(Figure::Hammer),
        "hammer",
        (6, 8),
        held(Blunt, [Heavy, Crushing], Trail::Heavy),
    ),
    arm(
        "Maul",
        Family::Hand(Figure::Maul),
        "maul",
        (6, 9),
        held(Blunt, [Crushing, Crushing], Trail::Heavy),
    ),
    arm(
        "Club",
        Family::Hand(Figure::Club),
        "club",
        (6, 10),
        held(Blunt, [Light, Heavy], Trail::Heavy),
    ),
    arm(
        "Pickaxe",
        Family::Hand(Figure::Pickaxe),
        "pickaxe_basalt",
        (6, 11),
        held(Pierce, [Heavy, Crushing], Trail::Heavy),
    ),
    arm(
        "Pistol",
        Family::Ranged(GunKind::FlintlockPistol),
        "flintlock_pistol",
        (GunKind::FlintlockPistol.family(), 20),
        gun(Shot, [Light, Light], Muzzle::Flash, false),
    ),
    arm(
        "Rifle",
        Family::Ranged(GunKind::MineralRifle),
        "mineral_rifle",
        (GunKind::MineralRifle.family(), 21),
        gun(Shot, [Heavy, Heavy], Muzzle::Flash, true),
    ),
    arm(
        "Shotgun",
        Family::Ranged(GunKind::Shotgun),
        "shotgun",
        (GunKind::Shotgun.family(), 22),
        gun(Shot, [Heavy, Heavy], Muzzle::Burst, true),
    ),
    arm(
        "Burst carbine",
        Family::Ranged(GunKind::BurstCarbine),
        "burst_carbine",
        (GunKind::BurstCarbine.family(), 23),
        gun(Shot, [Light, Light], Muzzle::Flash, true),
    ),
    arm(
        "Charge beam",
        Family::Ranged(GunKind::ChargeBeam),
        "charge_beam",
        (GunKind::ChargeBeam.family(), 24),
        gun(Shot, [Heavy, Crushing], Muzzle::Glow, false),
    ),
    arm(
        "Launcher",
        Family::Ranged(GunKind::Launcher),
        "launcher",
        (GunKind::Launcher.family(), 25),
        gun(Blast, [Crushing, Crushing], Muzzle::Thump, false),
    ),
    arm(
        "Bow",
        Family::Ranged(GunKind::Bow),
        "bow",
        (GunKind::Bow.family(), 26),
        gun(Pierce, [Light, Heavy], Muzzle::Snap, false),
    ),
];

/// Returns the catalogue entry of `family`.
pub fn weapon(family: Family) -> Option<&'static Weapon> {
    WEAPONS.iter().find(|weapon| weapon.family == family)
}

/// Returns the animation family of `family`, or 0 for a figure the catalogue does not list.
pub fn moveset_of(family: Family) -> u8 {
    weapon(family).map_or(0, |weapon| weapon.moveset)
}

/// Makes `times` hand weapons of `figure` with heads of `head` into `pack`, each in a free slot.
pub fn make(
    pack: &mut Pack,
    figure: Figure,
    head: Mineral,
    times: u16,
) -> Result<(), &'static str> {
    let form = form_of(figure).ok_or("No such weapon.")?;
    for _ in 0..times {
        pack.ensure_grid();
        if !pack.grid.iter().any(Option::is_none) {
            return Err("Pack full: free a slot for the weapon.");
        }
        let (recipe, materials) = form.made(head);
        pack.keep(recipe, materials);
    }
    Ok(())
}
