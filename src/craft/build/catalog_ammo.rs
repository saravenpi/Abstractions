//! Workshop recipes of the special rounds: what each load is made of, from the parts of animals,
//! wood and stones. A bullet takes powder, an arrow four sticks, a shell brimstone powder and a cell
//! its crystals; the load adds what does its work: a hard tip of horn, antler or shell over a hard
//! core for piercing, brimstone in a metal casing for explosive, a gland for poison, resin or the oil
//! of a gland with charcoal for fire, a gland steeped with bark for sleep, a crystal on copper for
//! shock. Every special round costs a part of an animal or scarce powder, as the elemental arrows of
//! Horizon Zero Dawn cost the parts of machines (https://horizonzerodawn.wiki.fextralife.com/Fire+Arrow).

use super::catalog::{Blueprint, BlueprintOutput, Category, Ingredient, IngredientNeed};
use crate::craft::gun::{Ammo, Load};
use crate::craft::matter::{ChargeKind, Class, Mineral, Stuff, WoodKind};

/// Returns `count` units of the exact stuff `stuff`.
const fn exact(stuff: Stuff, count: u16) -> Ingredient {
    Ingredient {
        need: IngredientNeed::Exact(stuff),
        count,
    }
}

/// One propellant charge, spark or brimstone.
const POWDER: Ingredient = Ingredient {
    need: IngredientNeed::AnyCharge,
    count: 1,
};

/// One brimstone powder: the charge of a shell.
const BRIMSTONE: Ingredient = exact(Stuff::Charge(ChargeKind::BrimstonePowder), 1);

/// Two brimstone powders: the charge of an explosive round.
const BURST: Ingredient = exact(Stuff::Charge(ChargeKind::BrimstonePowder), 2);

/// Four sticks: the shafts of four arrows.
const SHAFTS: Ingredient = exact(Stuff::Wood(WoodKind::Stick), 4);

/// One charcoal, which keeps a fire round burning.
const CHARCOAL: Ingredient = exact(Stuff::Wood(WoodKind::Charcoal), 1);

/// One log, whose bark steeps into a sedative.
const BARK: Ingredient = exact(Stuff::Wood(WoodKind::Log), 1);

/// One copper, which carries the charge of a shock round.
const COPPER: Ingredient = exact(Stuff::Mineral(Mineral::Copper), 1);

/// A hard tip: horn, antler or shell cut from a carcass.
const TIP: Ingredient = Ingredient {
    need: IngredientNeed::AnyPart {
        label: "horn, antler or shell (any animal)",
        classes: &[Class::Keratin, Class::Antler, Class::Cuticle],
        hint: "Cut a horn, an antler or a shell from a carcass with a crushing tool",
    },
    count: 1,
};

/// A gland drawn out of a carcass: venom, oil or sedative.
const GLAND: Ingredient = Ingredient {
    need: IngredientNeed::AnyPart {
        label: "gland (any animal)",
        classes: &[Class::Gland],
        hint: "Draw a gland out of a carcass with a pointed tool",
    },
    count: 1,
};

/// Something that burns: resin, or the oil of a gland.
const OIL: Ingredient = Ingredient {
    need: IngredientNeed::AnyPart {
        label: "resin or gland (any animal)",
        classes: &[Class::Resin, Class::Gland],
        hint: "Draw resin or a gland out of a carcass with a pointed tool",
    },
    count: 1,
};

/// A hard core stone for a piercing bullet.
const CORE: Ingredient = Ingredient {
    need: IngredientNeed::AnyMineral {
        label: "Obsidian, Flint, Corundum or Wolframite",
        allowed: &[
            Mineral::Obsidian,
            Mineral::Flint,
            Mineral::Corundum,
            Mineral::Wolframite,
        ],
        hint: "Break Flint or Obsidian rocks, or dig Corundum or Wolframite deep",
    },
    count: 1,
};

/// A metal casing for an explosive bullet.
const CASING: Ingredient = Ingredient {
    need: IngredientNeed::AnyMineral {
        label: "Pyrite, Galena or Copper",
        allowed: &[Mineral::Pyrite, Mineral::Galena, Mineral::Copper],
        hint: "Dig Copper >= 0.6m, Pyrite or Galena deeper",
    },
    count: 1,
};

/// A crystal that holds a charge: quartz or amethyst, which are piezoelectric.
const CRYSTAL: Ingredient = Ingredient {
    need: IngredientNeed::AnyMineral {
        label: "Quartz or Amethyst",
        allowed: &[Mineral::Quartz, Mineral::Amethyst],
        hint: "Surface Quartz or dig Amethyst",
    },
    count: 1,
};

/// Two crystals: the body of two shock cells.
const CRYSTALS: Ingredient = Ingredient {
    count: 2,
    ..CRYSTAL
};

/// Returns the recipe `id` called `name` that makes `count` rounds of `load` for `ammo` from
/// `inputs`.
const fn round(
    (id, name): (&'static str, &'static str),
    summary: &'static str,
    (ammo, load, count): (Ammo, Load, u16),
    inputs: &'static [Ingredient],
) -> Blueprint {
    Blueprint {
        id,
        name,
        summary,
        category: Category::Weapons,
        inputs,
        output: BlueprintOutput::Stack {
            stuff: Stuff::Round(ammo, load),
            count,
        },
    }
}

/// The recipes of every special round, bullets, arrows, shells then cells.
pub const ROUNDS: &[Blueprint] = &[
    round(
        ("piercing_bullets", "Piercing Bullets"),
        "Hard tips that go through shell and bone, and through a small animal. Less flesh damage.",
        (Ammo::Bullet, Load::Piercing, 6),
        &[POWDER, TIP, CORE],
    ),
    round(
        ("explosive_bullets", "Explosive Bullets"),
        "Burst where they stop: they stagger and hurt everything near, you too.",
        (Ammo::Bullet, Load::Explosive, 4),
        &[BURST, CASING],
    ),
    round(
        ("poison_bullets", "Poison Bullets"),
        "Venom that drains a living body. Nothing to shell, crystal or robots.",
        (Ammo::Bullet, Load::Poison, 6),
        &[POWDER, GLAND],
    ),
    round(
        ("fire_bullets", "Fire Bullets"),
        "Burning oil: fast damage over time, best on resin and fibre.",
        (Ammo::Bullet, Load::Fire, 6),
        &[POWDER, OIL, CHARCOAL],
    ),
    round(
        ("sleep_bullets", "Sleep Bullets"),
        "A sedative that slows an animal and calms its anger.",
        (Ammo::Bullet, Load::Sleep, 6),
        &[POWDER, GLAND, BARK],
    ),
    round(
        ("shock_bullets", "Shock Bullets"),
        "A charged crystal that stops an animal for a moment, best on wet bodies.",
        (Ammo::Bullet, Load::Shock, 6),
        &[POWDER, CRYSTAL, COPPER],
    ),
    round(
        ("piercing_arrows", "Piercing Arrows"),
        "Bodkin points of horn or shell that go through armour.",
        (Ammo::Arrow, Load::Piercing, 4),
        &[SHAFTS, TIP],
    ),
    round(
        ("explosive_arrows", "Explosive Arrows"),
        "Brimstone heads that burst where they stop.",
        (Ammo::Arrow, Load::Explosive, 4),
        &[SHAFTS, BURST],
    ),
    round(
        ("poison_arrows", "Poison Arrows"),
        "Heads dipped in venom from a gland.",
        (Ammo::Arrow, Load::Poison, 4),
        &[SHAFTS, GLAND],
    ),
    round(
        ("fire_arrows", "Fire Arrows"),
        "Heads wrapped in resin or gland oil, lit as they leave the bow.",
        (Ammo::Arrow, Load::Fire, 4),
        &[SHAFTS, OIL],
    ),
    round(
        ("sleep_arrows", "Sleep Arrows"),
        "Darts of gland and bark that slow and calm.",
        (Ammo::Arrow, Load::Sleep, 4),
        &[SHAFTS, GLAND, BARK],
    ),
    round(
        ("shock_arrows", "Shock Arrows"),
        "Crystal heads wound with copper that stop an animal for a moment.",
        (Ammo::Arrow, Load::Shock, 4),
        &[SHAFTS, CRYSTAL, COPPER],
    ),
    round(
        ("poison_shells", "Poison Shells"),
        "Launcher shells that burst into venom over everything near.",
        (Ammo::Shell, Load::Poison, 2),
        &[BRIMSTONE, GLAND],
    ),
    round(
        ("fire_shells", "Fire Shells"),
        "Launcher shells that set everything near alight.",
        (Ammo::Shell, Load::Fire, 2),
        &[BRIMSTONE, OIL],
    ),
    round(
        ("shock_shells", "Shock Shells"),
        "Launcher shells that stop everything near for a moment.",
        (Ammo::Shell, Load::Shock, 2),
        &[BRIMSTONE, CRYSTAL, COPPER],
    ),
    round(
        ("shock_cells", "Shock Cells"),
        "Overcharged cells for the charge beam that stop what they strike.",
        (Ammo::Cell, Load::Shock, 2),
        &[CRYSTALS, COPPER],
    ),
];
