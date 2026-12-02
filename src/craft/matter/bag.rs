//! Backpacks: bags sewn from animal hide that the robot wears on its back to carry more.

use serde::{Deserialize, Serialize};

use super::{Class, Material};

/// A backpack, by size.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Bag {
    /// A small hide bag: one more row.
    Satchel,
    /// A hide rucksack: two more rows.
    Rucksack,
    /// A framed pack with a bedroll and side pockets: three more rows.
    Expedition,
}

impl Bag {
    /// Every backpack, smallest first.
    pub const ALL: [Bag; 3] = [Bag::Satchel, Bag::Rucksack, Bag::Expedition];

    /// Most rows a backpack adds to the pack.
    pub const MOST_ROWS: usize = 3;

    /// Returns the number of rows of slots the backpack adds to the pack while it is worn.
    pub fn rows(self) -> usize {
        self as usize + 1
    }

    /// Returns the plain lowercase name.
    pub fn name(self) -> &'static str {
        match self {
            Bag::Satchel => "hide satchel",
            Bag::Rucksack => "hide rucksack",
            Bag::Expedition => "expedition pack",
        }
    }

    /// Returns the mass of the empty backpack, in kilograms.
    pub fn unit_mass(self) -> f32 {
        match self {
            Bag::Satchel => 0.6,
            Bag::Rucksack => 1.0,
            Bag::Expedition => 1.5,
        }
    }

    /// Returns the numbers of the hide it is sewn from.
    pub fn material(self) -> Material {
        Class::Hide.anchor()
    }
}
