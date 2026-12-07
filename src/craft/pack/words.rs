//! Words for the pack: the plain names of materials, wood, ammo, placeables, and tool shapes.

use crate::craft::build::{Build, Figure, Intent};
use crate::craft::gun::load::round_name;
use crate::craft::matter::{Mineral, Stuff};

/// Returns `name` with a capital first letter, as a toast or a line starts: names are ASCII.
pub fn capital(name: &str) -> String {
    let (first, rest) = name.split_at(name.len().min(1));
    format!("{}{rest}", first.to_ascii_uppercase())
}

/// Returns the lowercase name of `mineral`.
pub fn mineral_name(mineral: Mineral) -> &'static str {
    match mineral {
        Mineral::Basalt => "basalt",
        Mineral::Obsidian => "obsidian",
        Mineral::Flint => "flint",
        Mineral::Ice => "ice",
        Mineral::Quartz => "quartz",
        Mineral::Jade => "jade",
        Mineral::Ironstone => "ironstone",
        Mineral::Malachite => "malachite",
        Mineral::Brimstone => "brimstone",
        Mineral::Siderite => "siderite",
        Mineral::Copper => "copper",
        Mineral::Pyrite => "pyrite",
        Mineral::Galena => "galena",
        Mineral::Cobaltite => "cobaltite",
        Mineral::Cinnabar => "cinnabar",
        Mineral::Amethyst => "amethyst",
        Mineral::Ilmenite => "ilmenite",
        Mineral::Cryolite => "cryolite",
        Mineral::Chromite => "chromite",
        Mineral::Wolframite => "wolframite",
        Mineral::Corundum => "corundum",
        Mineral::Osmium => "osmium",
        Mineral::Moissanite => "moissanite",
        Mineral::Lonsdaleite => "lonsdaleite",
        Mineral::Clay => "clay",
        Mineral::Kerogen => "kerogen",
        Mineral::Troilite => "troilite",
    }
}

/// Returns the plain name of what `stuff` is.
pub fn called(stuff: &Stuff) -> &'static str {
    match stuff {
        Stuff::Tissue { class, .. } => class.name(),
        Stuff::Mineral(m) => mineral_name(*m),
        Stuff::Wood(wood) => wood.name(),
        Stuff::Charge(charge) => charge.name(),
        Stuff::Placeable(placeable) => placeable.name(),
        Stuff::Backpack(bag) => bag.name(),
        Stuff::Fitting(fitting) => fitting.name(),
        Stuff::Glowcap => "glowcap",
        Stuff::Device(device) => device.name(),
        Stuff::Bullet(m) => bullet_label(*m),
        Stuff::Round(ammo, load) => round_name(*ammo, *load),
    }
}

/// Returns a descriptive name for mineral bullets.
fn bullet_label(mineral: Mineral) -> &'static str {
    match mineral {
        Mineral::Basalt => "basalt slug",
        Mineral::Obsidian => "obsidian slug",
        Mineral::Flint => "flint slug",
        Mineral::Ice => "ice slug",
        Mineral::Quartz => "quartz slug",
        Mineral::Jade => "jade slug",
        Mineral::Ironstone => "ironstone slug",
        Mineral::Malachite => "malachite slug",
        Mineral::Brimstone => "brimstone slug",
        Mineral::Siderite => "siderite slug",
        Mineral::Copper => "copper bullet",
        Mineral::Pyrite => "pyrite bullet",
        Mineral::Galena => "galena bullet",
        Mineral::Cobaltite => "cobaltite bullet",
        Mineral::Cinnabar => "cinnabar bullet",
        Mineral::Amethyst => "amethyst bullet",
        Mineral::Ilmenite => "ilmenite bullet",
        Mineral::Cryolite => "cryolite bullet",
        Mineral::Chromite => "chromite bullet",
        Mineral::Wolframite => "wolframite bullet",
        Mineral::Corundum => "corundum bullet",
        Mineral::Osmium => "osmium slug",
        Mineral::Moissanite => "moissanite bullet",
        Mineral::Lonsdaleite => "lonsdaleite slug",
        Mineral::Clay => "clay slug",
        Mineral::Kerogen => "kerogen slug",
        Mineral::Troilite => "troilite bullet",
    }
}

/// Returns the word for a tool of `intent` built as `build`.
pub fn noun(intent: Intent, build: &Build) -> &'static str {
    Figure::of(intent, build).word()
}
