//! The mining ladder: the tier of a pick head, the tier a stone needs and how deep each tier digs.
//!
//! One rule makes the ladder. A head bites by its hardness (Mohs) and, when it is a tough metal,
//! holds by its strength; that gives the tier of the pick it makes. A stone needs a pick one tier
//! below the pick its own head makes, so each tier is made from what the tier under it breaks and
//! no tier is skipped: basalt or flint 1, copper 2, siderite 3, corundum 4, moissanite or
//! lonsdaleite 5. The hardest stone is the one exception: lonsdaleite, past [`APEX`], needs the top
//! tier itself, so the corundum pick breaks moissanite and only the moissanite pick lonsdaleite. A
//! pickaxe breaks rock at the tier of its head; a hammer, which strikes with a flat face, one tier
//! lower. A head cut from an animal or a plant is at most a stone pick. How deep each tier
//! digs is the second gate, see [`dig_depth_limit`].

use super::super::tune::{APEX, BITE, BRITTLE, METAL, TOUGH};
use crate::craft::build::Figure;
use crate::craft::matter::{Material, Mineral};
use crate::craft::wield::Held;

/// What the held tool breaks rock with.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Breaker {
    /// The bare hands.
    Hands,
    /// A pickaxe: a heavy point swung across the shaft.
    Pick,
    /// A hammer: a flat face.
    Hammer,
    /// Any other tool.
    Other,
}

/// Returns what `held` breaks rock with: the two tools the left mouse button breaks with when
/// drawn, see [`super::hold::breaks`], and any other tool as itself. A maul and a club are weapons:
/// drawn they swing, so they have no dig mode and no tier.
pub fn breaker(held: &Held) -> Breaker {
    let Some(hold) = held.0.as_ref() else {
        return Breaker::Hands;
    };
    match Figure::of(hold.intent, &hold.build) {
        Figure::Pickaxe => Breaker::Pick,
        Figure::Hammer => Breaker::Hammer,
        _ => Breaker::Other,
    }
}

/// Returns the tier (`0..=5`) of a pick head of `material`: the hardness band it bites at, or the
/// strength band of a tough metal, one lower for a brittle head that shatters.
pub fn head_tier(material: &Material) -> u8 {
    let band = |table: &[(u8, f32)], value: f32| {
        table
            .iter()
            .filter(|(_, from)| value >= *from)
            .map(|(tier, _)| *tier)
            .max()
            .unwrap_or(0)
    };
    let bite = band(&BITE, material.hardness);
    let metal = if material.toughness >= TOUGH {
        band(&METAL, material.strength)
    } else {
        0
    };
    let tier = bite.max(metal).min(5);
    if material.toughness < BRITTLE {
        tier.saturating_sub(1)
    } else {
        tier
    }
}

/// Returns the minimum pickaxe tier (`0..=5`) required to break `mineral`: one under the tier of
/// the pick its own head makes, or that tier itself for a stone as hard as [`APEX`].
pub fn mineral_tier(mineral: Mineral) -> u8 {
    let material = mineral.material();
    let below = u8::from(material.hardness < APEX);
    head_tier(&material).saturating_sub(below)
}

/// Returns the mining tier (`0..=5`) of `held`: 0 for bare hands and tools that do not strike rock,
/// the tier of its head for a pickaxe, one lower for a hammer. A head that is no
/// stone of the ground, cut from an animal or a plant, is at most a stone pick.
pub fn tool_tier(held: &Held) -> u8 {
    let Some(hold) = held.0.as_ref() else {
        return 0;
    };
    let head = &hold.build.head.material;
    let stone = Mineral::ALL.iter().any(|m| m.material() == *head);
    let tier = if stone {
        head_tier(head)
    } else {
        head_tier(head).min(1)
    };
    match breaker(held) {
        Breaker::Pick => tier,
        Breaker::Hammer => tier.saturating_sub(1),
        Breaker::Hands | Breaker::Other => 0,
    }
}

/// Returns the maximum underground dig depth in meters reachable with a `tier` pickaxe.
pub fn dig_depth_limit(tier: u8) -> f32 {
    match tier {
        0 => 1.2,
        1 => 2.5,
        2 => 4.5,
        3 => 6.5,
        4 => 8.5,
        _ => f32::INFINITY,
    }
}

/// Returns what the HUD names a required pickaxe `tier` by: the tier and the stone it is made of.
pub fn tier_name(tier: u8) -> &'static str {
    match tier {
        0 => "bare hands",
        1 => "a tier 1 pickaxe (basalt or flint)",
        2 => "a tier 2 pickaxe (copper)",
        3 => "a tier 3 pickaxe (siderite)",
        4 => "a tier 4 pickaxe (corundum)",
        _ => "a tier 5 pickaxe (moissanite or lonsdaleite)",
    }
}

/// Returns the multiplier of what a blow on rock or ground breaks: a pick or a hammer most.
pub fn break_scale(held: &Held) -> f32 {
    match breaker(held) {
        Breaker::Pick | Breaker::Hammer => 2.5,
        Breaker::Other => 1.25,
        Breaker::Hands => 1.0,
    }
}

/// Returns quarry yield multiplier: starter Basalt yields `0.45x` bare-handed to avoid soft-locks.
pub fn quarry_scale(held: &Held, stone: Mineral) -> f32 {
    if stone == Mineral::Basalt && tool_tier(held) == 0 {
        0.45
    } else {
        break_scale(held)
    }
}
