//! Workshop recipes of the weapon catalogue: the hand weapons, built from sticks and a head mineral,
//! and the guns past the pistol and the rifle. The second ingredient of each sets the head or the
//! barrel, as for the firearms of the main catalogue: the ore chosen in the workshop when the pack
//! holds it, else the most common one the pack holds.

use super::catalog::{Blueprint, BlueprintOutput, Category, Ingredient, IngredientNeed};
use super::look::Figure;
use crate::craft::arms::HEADS;
use crate::craft::gun::GunKind;
use crate::craft::matter::{ChargeKind, Mineral, Stuff, WoodKind};

/// Metals and heavy ores a shotgun, a carbine or a launcher tube is made of, most common first.
const TUBES: &[Mineral] = &[
    Mineral::Ironstone,
    Mineral::Copper,
    Mineral::Cobaltite,
    Mineral::Ilmenite,
    Mineral::Chromite,
    Mineral::Siderite,
];

/// What the workshop calls the minerals of [`TUBES`], and where they lie.
const TUBE_WORDS: (&str, &str) = (
    "Ironstone, Copper, Cobaltite, Ilmenite, Chromite or Siderite",
    "Break Ironstone on dry worlds, or dig Copper >= 0.6m or Siderite >= 2m on any world",
);

/// Dense ores a charge beam emitter is made of, most common first.
const EMITTERS: &[Mineral] = &[
    Mineral::Cobaltite,
    Mineral::Chromite,
    Mineral::Wolframite,
    Mineral::Osmium,
];

/// What the workshop calls the minerals of [`EMITTERS`], and where they lie.
const EMITTER_WORDS: (&str, &str) = (
    "Cobaltite, Chromite, Wolframite or Osmium",
    "Dig Cobaltite >= 1.6m on ice, barren or ocean worlds, or Chromite >= 2.2m on dry ones",
);

/// Returns `count` sticks.
pub(super) const fn sticks(count: u16) -> Ingredient {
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

/// Returns `count` units of the head mineral, which sets the weapon's tier.
const fn heads(count: u16) -> Ingredient {
    let need = IngredientNeed::AnyMineral {
        label: "Stone, metal or alien ore that holds an edge",
        allowed: &HEADS,
        hint: "Basalt lies on every world and Flint on wet ones; metals and alien ores lie deeper",
    };
    Ingredient { need, count }
}

/// Returns `count` units of any mineral of `allowed`, shown and found as `(label, hint)` say.
const fn any(
    allowed: &'static [Mineral],
    (label, hint): (&'static str, &'static str),
    count: u16,
) -> Ingredient {
    let need = IngredientNeed::AnyMineral {
        label,
        allowed,
        hint,
    };
    Ingredient { need, count }
}

/// Returns `count` units of `mineral`.
pub(super) const fn ore(mineral: Mineral, count: u16) -> Ingredient {
    Ingredient {
        need: IngredientNeed::Exact(Stuff::Mineral(mineral)),
        count,
    }
}

/// Two brimstone powders: what primes the tube of a launcher, as it fills its shells.
const PRIMER: Ingredient = Ingredient {
    need: IngredientNeed::Exact(Stuff::Charge(ChargeKind::BrimstonePowder)),
    count: 2,
};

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
        inputs: &[sticks(4), heads(4)],
        output: BlueprintOutput::Melee(Figure::Blade),
    },
    Blueprint {
        id: "greatsword",
        name: "Greatsword",
        summary: "Two-handed blade: wide slow arcs that break poise.",
        category: Category::Weapons,
        inputs: &[sticks(8), heads(7)],
        output: BlueprintOutput::Melee(Figure::Greatsword),
    },
    Blueprint {
        id: "glaive",
        name: "Glaive",
        summary: "A blade on a long haft: sweeps that keep animals at bay.",
        category: Category::Weapons,
        inputs: &[sticks(11), heads(7)],
        output: BlueprintOutput::Melee(Figure::Glaive),
    },
    Blueprint {
        id: "axe",
        name: "Axe",
        summary: "Heavy head on a short haft: hard chops, slow recovery.",
        category: Category::Weapons,
        inputs: &[sticks(6), heads(6)],
        output: BlueprintOutput::Melee(Figure::Axe),
    },
    Blueprint {
        id: "spear",
        name: "Spear",
        summary: "Long two-handed thrusts: the longest reach in hand.",
        category: Category::Weapons,
        inputs: &[sticks(8), heads(3)],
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
        summary: "Short haft and a dense head: blows through shell. Breaks rock a tier below a pickaxe.",
        category: Category::Weapons,
        inputs: &[sticks(5), heads(6)],
        output: BlueprintOutput::Melee(Figure::Hammer),
    },
    Blueprint {
        id: "maul",
        name: "Maul",
        summary: "Two-handed hammer: the slowest swing and the hardest blow.",
        category: Category::Weapons,
        inputs: &[sticks(11), heads(11)],
        output: BlueprintOutput::Melee(Figure::Maul),
    },
    Blueprint {
        id: "club",
        name: "Club",
        summary: "Thick haft with a stone knob: light blunt blows.",
        category: Category::Weapons,
        inputs: &[sticks(12), heads(5)],
        output: BlueprintOutput::Melee(Figure::Club),
    },
    Blueprint {
        id: "shotgun",
        name: "Shotgun",
        summary: "Two barrels of eight pellets each: deadly close, weak far.",
        category: Category::Weapons,
        inputs: &[planks(3), any(TUBES, TUBE_WORDS, 4), ore(Mineral::Flint, 1)],
        output: BlueprintOutput::Firearm(GunKind::Shotgun),
    },
    Blueprint {
        id: "burst_carbine",
        name: "Burst Carbine",
        summary: "Twelve rounds, three per pull: steady fire at middle range.",
        category: Category::Weapons,
        inputs: &[
            planks(2),
            any(TUBES, TUBE_WORDS, 4),
            ore(Mineral::Copper, 2),
        ],
        output: BlueprintOutput::Firearm(GunKind::BurstCarbine),
    },
    Blueprint {
        id: "charge_beam",
        name: "Charge Beam",
        summary: "Hold to charge, release to fire a near-straight bolt. Cryolite cools the emitter.",
        category: Category::Weapons,
        inputs: &[
            planks(2),
            any(EMITTERS, EMITTER_WORDS, 4),
            ore(Mineral::Cryolite, 2),
            ore(Mineral::Copper, 3),
        ],
        output: BlueprintOutput::Firearm(GunKind::ChargeBeam),
    },
    Blueprint {
        id: "launcher",
        name: "Launcher",
        summary: "Lobs one brimstone shell that bursts on impact.",
        category: Category::Weapons,
        inputs: &[planks(2), any(TUBES, TUBE_WORDS, 6), PRIMER],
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
