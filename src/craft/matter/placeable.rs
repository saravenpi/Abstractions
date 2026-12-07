//! Craftable world structures placed on terrain and cast bullets.

use serde::{Deserialize, Serialize};

use super::wood::WoodKind;
use super::{Material, Mineral, Stuff};
use crate::craft::build::made_mass;

/// Craftable structures placed onto a planet's ground and shared in multiplayer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum PlaceableKind {
    /// Shared 24-slot wooden & mineral chest persisted in single-player, LAN, and dedicated servers.
    Chest,
    /// Standing torch that illuminates its surroundings with a warm flame light.
    Torch,
    /// Crafting station: aimed at, it opens every recipe.
    Workbench,
}

impl PlaceableKind {
    /// Plain lowercase name.
    pub fn name(self) -> &'static str {
        match self {
            PlaceableKind::Chest => "chest",
            PlaceableKind::Torch => "torch",
            PlaceableKind::Workbench => "workbench",
        }
    }

    /// Physical mass in kilograms per item: its boards, sticks and metal less the offcuts.
    pub fn unit_mass(self) -> f32 {
        made_mass(&Stuff::Placeable(self))
    }

    /// Structural material properties for ground drop physics and collision bounds.
    pub fn material(self) -> Material {
        WoodKind::Plank.material()
    }
}

/// Mass in kilograms of one crafted bullet cast from `mineral`: its share of the ore and powder of
/// a batch, less the sprue.
pub fn bullet_mass(mineral: Mineral) -> f32 {
    made_mass(&Stuff::Bullet(mineral))
}
