//! Workshop recipes of the weapon catalogue: the hand weapons, built from sticks and the best head
//! mineral the pack holds, and the guns past the pistol and the rifle. The second ingredient of
//! each sets the head or the barrel, as for the firearms of the main catalogue.

use super::catalog::{Blueprint, BlueprintOutput, Category, Ingredient, IngredientNeed};
use super::look::Figure;
use crate::craft::arms::HEADS;
use crate::craft::gun::GunKind;
use crate::craft::matter::{Mineral, Stuff, WoodKind};

/// Metal ores a shotgun, a carbine or a launcher tube is made of, best first.
const TUBES: &[Mineral] = &[
    Mineral::Chromite,
    Mineral::Cobaltite,
    Mineral::Ilmenite,
    Mineral::Siderite,
    Mineral::Ironstone,
    Mineral::Copper,
];

/// Dense metals a charge beam emitter is made of, best first.
const EMITTERS: &[Mineral] = &[
    Mineral::Osmium,
    Mineral::Wolframite,
    Mineral::Chromite,
    Mineral::Cobaltite,
];

/// Crystals that focus a charge beam, best first.
const LENSES: &[Mineral] = &[Mineral::Corundum, Mineral::Amethyst, Mineral::Quartz];

/// Returns `count` sticks.
const fn sticks(count: u16) -> Ingredient {
    Ingredient {
        need: IngredientNeed::Exact(Stuff::Wood(WoodKind::Stick)),
        count,
    }
}

/// Returns `count` planks.
const fn planks(count: u16) -> Ingredient {
    Ingredient {
        need: IngredientNeed::Exact(Stuff::Wood(WoodKind::Plank)),
        count,
    }
}

/// Returns `count` units of the best head mineral carried, which sets the weapon's tier.
const fn heads(count: u16) -> Ingredient {
    let need = IngredientNeed::AnyMineral {
        label: "Stone, metal or alien ore that holds an edge",
        allowed: &HEADS,
        hint: "Flint and Basalt lie on the surface; metals and alien ores lie deeper",
    };
    Ingredient { need, count }
}

/// Returns `count` units of any mineral of `allowed`, shown as `label`.
const fn any(allowed: &'static [Mineral], label: &'static str, count: u16) -> Ingredient {
    let need = IngredientNeed::AnyMineral {
        label,
        allowed,
        hint: "Dig underground seams (>= 0.6-1.8m) for deep ores",
    };
    Ingredient { need, count }
}

/// Returns `count` units of `mineral`.
const fn ore(mineral: Mineral, count: u16) -> Ingredient {
    Ingredient {
        need: IngredientNeed::Exact(Stuff::Mineral(mineral)),
        count,
    }
}

/// Recipes of the weapon catalogue, shown in the Weapons tab after the main catalogue.
pub(super) const ARMS: &[Blueprint] = &[
    Blueprint {
        id: "knife",
        name: "Knife",
        summary: "Short fast blade: quick slashes and stabs, cheap on stamina.",
        category: Category::Weapons,
        inputs: &[sticks(2), heads(1)],
        output: BlueprintOutput::Melee(Figure::Knife),
    },
    Blueprint {
        id: "sword",
        name: "Sword",
        summary: "One-handed blade with a guard: the all-round middle.",
        category: Category::Weapons,
        inputs: &[sticks(4), heads(3)],
        output: BlueprintOutput::Melee(Figure::Blade),
    },
    Blueprint {
        id: "greatsword",
        name: "Greatsword",
        summary: "Two-handed blade: wide slow arcs that break poise.",
        category: Category::Weapons,
        inputs: &[sticks(8), heads(5)],
        output: BlueprintOutput::Melee(Figure::Greatsword),
    },
    Blueprint {
        id: "glaive",
        name: "Glaive",
        summary: "A blade on a long haft: sweeps that keep animals at bay.",
        category: Category::Weapons,
        inputs: &[sticks(11), heads(4)],
        output: BlueprintOutput::Melee(Figure::Glaive),
    },
    Blueprint {
        id: "axe",
        name: "Axe",
        summary: "Heavy head on a short haft: hard chops, slow recovery.",
        category: Category::Weapons,
        inputs: &[sticks(6), heads(5)],
        output: BlueprintOutput::Melee(Figure::Axe),
    },
    Blueprint {
        id: "spear",
        name: "Spear",
        summary: "Long two-handed thrusts: the longest reach in hand.",
        category: Category::Weapons,
        inputs: &[sticks(8), heads(2)],
        output: BlueprintOutput::Melee(Figure::Spear),
    },
    Blueprint {
        id: "javelin",
        name: "Javelin",
        summary: "Light spear made to be thrown, and to stab when held.",
        category: Category::Weapons,
        inputs: &[sticks(5), heads(2)],
        output: BlueprintOutput::Melee(Figure::Javelin),
    },
    Blueprint {
        id: "hammer",
        name: "Hammer",
        summary: "Short haft and a dense head: crushing blows through shell.",
        category: Category::Weapons,
        inputs: &[sticks(5), heads(5)],
        output: BlueprintOutput::Melee(Figure::Hammer),
    },
    Blueprint {
        id: "maul",
        name: "Maul",
        summary: "Two-handed hammer: the slowest swing and the hardest blow.",
        category: Category::Weapons,
        inputs: &[sticks(11), heads(8)],
        output: BlueprintOutput::Melee(Figure::Maul),
    },
    Blueprint {
        id: "club",
        name: "Club",
        summary: "Thick haft with a stone knob: light blunt blows.",
        category: Category::Weapons,
        inputs: &[sticks(12), heads(3)],
        output: BlueprintOutput::Melee(Figure::Club),
    },
    Blueprint {
        id: "shotgun",
        name: "Shotgun",
        summary: "Two barrels of eight pellets each: deadly close, weak far.",
        category: Category::Weapons,
        inputs: &[
            planks(3),
            any(
                TUBES,
                "Chromite, Cobaltite, Ilmenite, Siderite, Ironstone or Copper",
                4,
            ),
            ore(Mineral::Flint, 1),
        ],
        output: BlueprintOutput::Firearm(GunKind::Shotgun),
    },
    Blueprint {
        id: "burst_carbine",
        name: "Burst Carbine",
        summary: "Twelve rounds, three per pull: steady fire at middle range.",
        category: Category::Weapons,
        inputs: &[
            planks(2),
            any(
                TUBES,
                "Chromite, Cobaltite, Ilmenite, Siderite, Ironstone or Copper",
                4,
            ),
            ore(Mineral::Copper, 2),
        ],
        output: BlueprintOutput::Firearm(GunKind::BurstCarbine),
    },
    Blueprint {
        id: "charge_beam",
        name: "Charge Beam",
        summary: "Hold to charge, release to fire a near-straight bolt. Runs on crystal cells.",
        category: Category::Weapons,
        inputs: &[
            planks(2),
            any(EMITTERS, "Osmium, Wolframite, Chromite or Cobaltite", 4),
            any(LENSES, "Corundum, Amethyst or Quartz", 2),
            ore(Mineral::Copper, 3),
        ],
        output: BlueprintOutput::Firearm(GunKind::ChargeBeam),
    },
    Blueprint {
        id: "launcher",
        name: "Launcher",
        summary: "Lobs one brimstone shell that bursts on impact.",
        category: Category::Weapons,
        inputs: &[
            planks(2),
            any(
                TUBES,
                "Chromite, Cobaltite, Ilmenite, Siderite, Ironstone or Copper",
                6,
            ),
            ore(Mineral::Brimstone, 2),
        ],
        output: BlueprintOutput::Firearm(GunKind::Launcher),
    },
    Blueprint {
        id: "bow",
        name: "Bow",
        summary: "Silent recurve bow: draw longer for a faster arrow. Shoots sticks as arrows.",
        category: Category::Weapons,
        inputs: &[
            sticks(4),
            Ingredient {
                need: IngredientNeed::AnyHide,
                count: 1,
            },
        ],
        output: BlueprintOutput::Firearm(GunKind::Bow),
    },
];
