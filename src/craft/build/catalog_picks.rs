//! Workshop recipes of the pickaxes, one rung of the mining ladder each: a stick haft and a head of
//! one named stone. A stone needs a pick one tier below the pick its own head makes, so each pick is
//! made from what the pick under it breaks: basalt or flint, copper, siderite, corundum, then
//! moissanite or lonsdaleite. See [`crate::craft::pack::tier`].

use super::catalog::{Blueprint, BlueprintOutput, Category, Ingredient};
use super::catalog_arms::{ore, sticks};
use super::look::Figure;
use crate::craft::matter::Mineral;

/// Returns the recipe `id` called `name`, saying `summary`, of a pickaxe made of `inputs`: three
/// sticks and three units of its head stone.
const fn pick(
    (id, name): (&'static str, &'static str),
    summary: &'static str,
    inputs: &'static [Ingredient],
) -> Blueprint {
    Blueprint {
        id,
        name,
        summary,
        category: Category::Basics,
        inputs,
        output: BlueprintOutput::Melee(Figure::Pickaxe),
    }
}

/// The pickaxes, lowest tier first.
pub(super) const PICKS: &[Blueprint] = &[
    pick(
        ("pickaxe_basalt", "Basalt pickaxe"),
        "Tier 1, knapped by hand. Breaks copper and digs to 2.5 m.",
        &[sticks(3), ore(Mineral::Basalt, 3)],
    ),
    pick(
        ("pickaxe_flint", "Flint pickaxe"),
        "Tier 1, knapped by hand. Breaks copper and digs to 2.5 m.",
        &[sticks(3), ore(Mineral::Flint, 3)],
    ),
    pick(
        ("pickaxe_copper", "Copper pickaxe"),
        "Tier 2. Breaks siderite, the meteoric iron buried 2 m down, and digs to 4.5 m.",
        &[sticks(3), ore(Mineral::Copper, 3)],
    ),
    pick(
        ("pickaxe_siderite", "Siderite pickaxe"),
        "Tier 3, meteoric iron. Breaks corundum and digs to 6.5 m.",
        &[sticks(3), ore(Mineral::Siderite, 3)],
    ),
    pick(
        ("pickaxe_corundum", "Corundum pickaxe"),
        "Tier 4. Breaks moissanite and digs to 8.5 m, short of the lonsdaleite veins at 9 m.",
        &[sticks(3), ore(Mineral::Corundum, 3)],
    ),
    pick(
        ("pickaxe_moissanite", "Moissanite pickaxe"),
        "Tier 5, the top: digs as deep as you go, down to the lonsdaleite veins from 9 m.",
        &[sticks(3), ore(Mineral::Moissanite, 3)],
    ),
    pick(
        ("pickaxe_lonsdaleite", "Lonsdaleite pickaxe"),
        "Tier 5, the top: digs as deep as you go, down to the lonsdaleite veins from 9 m.",
        &[sticks(3), ore(Mineral::Lonsdaleite, 3)],
    ),
];
