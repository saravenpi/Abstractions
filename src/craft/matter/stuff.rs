//! Stuff: a compact reference to one carried material, bullet, special round, powder, wood,
//! placeable, backpack, glowcap or ship fitting.

use serde::{Deserialize, Serialize};

use super::tune::{CELL_STACK, GLOWCAP, GRADE, TORCH_STACK, UNIT_VOLUME};
use super::wood::{ChargeKind, PlaceableKind, WoodKind, bullet_mass};
use super::{Bag, Class, Device, Material, Mineral, Treatments, material};
use crate::craft::fit::Fitting;
use crate::craft::gun::{Ammo, Load};
use crate::craft::pack::STACK_MAX;
use crate::life::Tissue;

/// Writes a 64-bit seed as decimal text in human-readable formats and as a plain integer in binary ones.
mod seed {
    use serde::{Deserialize, Deserializer, Serializer, de::Error};

    /// Writes `seed` as decimal text.
    pub fn serialize<S: Serializer>(seed: &u64, to: S) -> Result<S::Ok, S::Error> {
        if to.is_human_readable() {
            to.collect_str(seed)
        } else {
            to.serialize_u64(*seed)
        }
    }

    /// Reads a seed written by [`serialize`].
    pub fn deserialize<'de, D: Deserializer<'de>>(from: D) -> Result<u64, D::Error> {
        if from.is_human_readable() {
            String::deserialize(from)?.parse().map_err(D::Error::custom)
        } else {
            u64::deserialize(from)
        }
    }
}

/// How cleanly the animal a tissue came from was killed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Grade {
    /// One hit on a weak point.
    Clean,
    /// Two or three hits.
    Good,
    /// More hits, or a crushing blow that bruised the tissue.
    Poor,
}

impl Grade {
    /// Returns the grade of a kill that took `hits` hits, `blunt` when a crushing blow landed.
    pub fn of(hits: u8, blunt: bool) -> Self {
        match (hits, blunt) {
            (_, true) => Grade::Poor,
            (0..=1, false) => Grade::Clean,
            (2..=3, false) => Grade::Good,
            _ => Grade::Poor,
        }
    }

    /// Returns the share of strength and toughness the tissue keeps, 0 to 1.
    pub fn quality(self) -> f32 {
        GRADE[self as usize]
    }
}

/// One stackable material or item a player carries.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Stuff {
    /// A tissue harvested from an animal.
    Tissue {
        /// Terrain seed of the planet the species lives on, written as text: a TOML integer stops at
        /// i64::MAX.
        #[serde(with = "seed")]
        planet: u64,
        /// Index of the species in that planet's life.
        species: u16,
        /// Index of the tissue in the species' tissue list.
        tissue: u8,
        /// The class the harvested part gave.
        class: Class,
        /// How cleanly it was killed.
        grade: Grade,
        /// What was done to it since.
        treated: Treatments,
    },
    /// A stone picked up from the ground or mined underground.
    Mineral(Mineral),
    /// Harvested log or crafted lumber, stick, or charcoal.
    Wood(WoodKind),
    /// Propellant powder for crafting bullets.
    Charge(ChargeKind),
    /// Firearm ammunition cast from a mineral.
    Bullet(Mineral),
    /// A craftable world object such as a chest or torch.
    Placeable(PlaceableKind),
    /// A backpack sewn from hide, worn on the back to carry more.
    Backpack(Bag),
    /// A special round for guns of an ammo: piercing, explosive, poison, fire, sleep or shock.
    Round(Ammo, Load),
    /// A glowing cap picked from the giant fungi of a cave: its tough mycelium binds a joint.
    Glowcap,
    /// A made electric device: the hand flashlight or a cell that powers it.
    Device(Device),
    /// A fitting for a mount point of the ship, carried until it is fitted in the hold. Added
    /// last: the tags of the older stuff stay the same.
    Fitting(Fitting),
}

impl Stuff {
    /// Returns the numbers of this stuff, reading the species' `tissue` for a harvested tissue.
    pub fn material(&self, tissue: Option<&Tissue>) -> Option<Material> {
        match *self {
            Stuff::Mineral(mineral) => Some(mineral.material()),
            Stuff::Wood(wood) => Some(wood.material()),
            Stuff::Charge(charge) => Some(charge.material()),
            Stuff::Bullet(mineral) => Some(mineral.material()),
            Stuff::Placeable(placeable) => Some(placeable.material()),
            Stuff::Backpack(bag) => Some(bag.material()),
            Stuff::Device(device) => Some(device.material()),
            Stuff::Fitting(fitting) => Some(fitting.material()),
            Stuff::Round(_, load) => load.core().map(Mineral::material),
            Stuff::Glowcap => Some(GLOWCAP),
            Stuff::Tissue {
                class,
                grade,
                treated,
                ..
            } => material(class, tissue?, grade).map(|m| treated.apply(m)),
        }
    }

    /// Returns the physical mass in kilograms of one discrete item in a stack of `self`. A unit of
    /// loose matter, stone, tissue or fungus, is [`UNIT_VOLUME`] of its material.
    pub fn unit_mass(&self) -> f32 {
        match *self {
            Stuff::Wood(wood) => wood.unit_mass(),
            Stuff::Charge(charge) => charge.unit_mass(),
            Stuff::Bullet(mineral) => bullet_mass(mineral),
            Stuff::Placeable(placeable) => placeable.unit_mass(),
            Stuff::Backpack(bag) => bag.unit_mass(),
            Stuff::Device(device) => device.unit_mass(),
            Stuff::Fitting(fitting) => fitting.unit_mass(),
            Stuff::Round(Ammo::Arrow, _) => WoodKind::Stick.unit_mass(),
            Stuff::Round(Ammo::Shell, _) => ChargeKind::BrimstonePowder.unit_mass(),
            Stuff::Round(Ammo::Cell, load) => load.core().unwrap_or(Mineral::Basalt).unit_mass(),
            Stuff::Round(Ammo::Bullet, load) => bullet_mass(load.core().unwrap_or(Mineral::Basalt)),
            Stuff::Mineral(mineral) => mineral.unit_mass(),
            Stuff::Tissue { class, .. } => class.anchor().density * UNIT_VOLUME,
            Stuff::Glowcap => GLOWCAP.density * UNIT_VOLUME,
        }
    }

    /// Returns how many of this stuff one slot of the pack holds. Loose matter stacks to
    /// [`STACK_MAX`]: stones, wood, plain bullets and powder, which is also the launcher's shell, a
    /// scoop of loose brimstone the tube packs as it loads. A finished special round stacks fewer,
    /// by its load, the cased and primed explosive fewest. A torch stacks to [`TORCH_STACK`], and
    /// what is worn, placed or fitted as one piece, a backpack, a chest, a workbench or a ship
    /// fitting, one to a slot. A flashlight and a breaker are held alone, and cells and blasting
    /// charges stack to [`CELL_STACK`].
    pub fn stack(&self) -> u16 {
        match *self {
            Stuff::Round(_, load) => load.stack().min(STACK_MAX),
            Stuff::Placeable(PlaceableKind::Torch) => TORCH_STACK,
            Stuff::Device(Device::Cell | Device::Blast) => CELL_STACK,
            Stuff::Placeable(_) | Stuff::Backpack(_) | Stuff::Device(_) | Stuff::Fitting(_) => 1,
            _ => STACK_MAX,
        }
    }
}
