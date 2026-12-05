//! Workshop recipes of the special rounds: what each load is made of, from the parts of animals,
//! wood and stones. A bullet takes powder, an arrow four sticks, a shell brimstone powder and a cell
//! its crystals; the load adds what does its work. Each load has one core stone,
//! [`crate::craft::gun::Load::core`], and every recipe of that load asks for exactly one of it, so a
//! round weighs and strikes as the stone it holds: a flint core for piercing, brimstone in a copper
//! casing for explosive, a gland soaked into porous malachite for poison, resin or gland oil lit by a
//! pyrite striker for fire, a gland steeped with bark in an amethyst bead for sleep, quartz on copper
//! for shock. Every special round costs a part of an animal or scarce powder, as the elemental arrows
//! of Horizon Zero Dawn cost the parts of machines
//! (https://horizonzerodawn.wiki.fextralife.com/Fire+Arrow).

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

/// One log, whose bark steeps into a sedative.
const BARK: Ingredient = exact(Stuff::Wood(WoodKind::Log), 1);

/// One copper: the casing of an explosive round, the wire of a shock round.
const COPPER: Ingredient = exact(Stuff::Mineral(Mineral::Copper), 1);

/// One flint: the hard core of a piercing round.
const FLINT: Ingredient = exact(Stuff::Mineral(Mineral::Flint), 1);

/// One malachite: the porous bead that holds the venom of a poison round.
const MALACHITE: Ingredient = exact(Stuff::Mineral(Mineral::Malachite), 1);

/// One pyrite: the striker that lights a fire round.
const PYRITE: Ingredient = exact(Stuff::Mineral(Mineral::Pyrite), 1);

/// One amethyst: the bead that holds the sedative of a sleep round.
const AMETHYST: Ingredient = exact(Stuff::Mineral(Mineral::Amethyst), 1);

/// A hard tip: horn, antler, shell or bone cut from a carcass. Bone points tipped arrows and
/// spears long before metal did.
const TIP: Ingredient = Ingredient {
    need: IngredientNeed::AnyPart {
        label: "horn, antler, shell or bone (any animal)",
        classes: &[Class::Keratin, Class::Antler, Class::Cuticle, Class::Bone],
        hint: "Cut a horn off a carcass with an edged tool, or break off an antler, a shell or a bone with a crushing one",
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

/// One quartz: the piezoelectric crystal that holds the charge of a shock round.
const QUARTZ: Ingredient = exact(Stuff::Mineral(Mineral::Quartz), 1);

/// Two quartz: the body of two shock cells.
const QUARTZES: Ingredient = exact(Stuff::Mineral(Mineral::Quartz), 2);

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
        "Flint cores under a cap of horn, shell or bone that go through shell, bone and a small animal. Less flesh damage.",
        (Ammo::Bullet, Load::Piercing, 6),
        &[POWDER, TIP, FLINT],
    ),
    round(
        ("explosive_bullets", "Explosive Bullets"),
        "Brimstone in a copper casing: they burst, stagger and hurt everything near, you too.",
        (Ammo::Bullet, Load::Explosive, 4),
        &[BURST, COPPER],
    ),
    round(
        ("poison_bullets", "Poison Bullets"),
        "Venom in a malachite bead that drains a living body. Nothing to shell, crystal or robots.",
        (Ammo::Bullet, Load::Poison, 6),
        &[POWDER, GLAND, MALACHITE],
    ),
    round(
        ("fire_bullets", "Fire Bullets"),
        "Burning oil lit by pyrite: fast damage over time, best on resin and fibre.",
        (Ammo::Bullet, Load::Fire, 6),
        &[POWDER, OIL, PYRITE],
    ),
    round(
        ("sleep_bullets", "Sleep Bullets"),
        "A sedative in an amethyst bead that slows an animal and calms its anger.",
        (Ammo::Bullet, Load::Sleep, 6),
        &[POWDER, GLAND, BARK, AMETHYST],
    ),
    round(
        ("shock_bullets", "Shock Bullets"),
        "A charged crystal that stops an animal for a moment, best on wet bodies.",
        (Ammo::Bullet, Load::Shock, 6),
        &[POWDER, QUARTZ, COPPER],
    ),
    round(
        ("piercing_arrows", "Piercing Arrows"),
        "Bodkin points of flint under a horn cap that go through shell and bone.",
        (Ammo::Arrow, Load::Piercing, 4),
        &[SHAFTS, TIP, FLINT],
    ),
    round(
        ("explosive_arrows", "Explosive Arrows"),
        "Brimstone heads in a copper cap that burst where they stop.",
        (Ammo::Arrow, Load::Explosive, 4),
        &[SHAFTS, BURST, COPPER],
    ),
    round(
        ("poison_arrows", "Poison Arrows"),
        "Malachite heads soaked in venom from a gland.",
        (Ammo::Arrow, Load::Poison, 4),
        &[SHAFTS, GLAND, MALACHITE],
    ),
    round(
        ("fire_arrows", "Fire Arrows"),
        "Heads wrapped in resin or gland oil, lit by a pyrite striker as they leave the bow.",
        (Ammo::Arrow, Load::Fire, 4),
        &[SHAFTS, OIL, PYRITE],
    ),
    round(
        ("sleep_arrows", "Sleep Arrows"),
        "Amethyst darts of gland and bark that slow and calm.",
        (Ammo::Arrow, Load::Sleep, 4),
        &[SHAFTS, GLAND, BARK, AMETHYST],
    ),
    round(
        ("shock_arrows", "Shock Arrows"),
        "Quartz heads wound with copper that stop an animal for a moment.",
        (Ammo::Arrow, Load::Shock, 4),
        &[SHAFTS, QUARTZ, COPPER],
    ),
    round(
        ("poison_shells", "Poison Shells"),
        "Launcher shells that burst into venom over everything near.",
        (Ammo::Shell, Load::Poison, 2),
        &[BRIMSTONE, GLAND, MALACHITE],
    ),
    round(
        ("fire_shells", "Fire Shells"),
        "Launcher shells that set everything near alight.",
        (Ammo::Shell, Load::Fire, 2),
        &[BRIMSTONE, OIL, PYRITE],
    ),
    round(
        ("shock_shells", "Shock Shells"),
        "Launcher shells that stop everything near for a moment.",
        (Ammo::Shell, Load::Shock, 2),
        &[BRIMSTONE, QUARTZ, COPPER],
    ),
    round(
        ("shock_cells", "Shock Cells"),
        "Overcharged cells for the charge beam that stop what they strike.",
        (Ammo::Cell, Load::Shock, 2),
        &[QUARTZES, COPPER],
    ),
];
