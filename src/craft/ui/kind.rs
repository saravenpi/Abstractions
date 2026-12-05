//! The icon of each material, from the icon font.

use crate::craft::gun::Load;
use crate::craft::matter::{Class, Mineral, Stuff};
use crate::ui::{Icon, sign};

/// Returns the fallback icon-font glyph for a carried material.
pub fn material_icon(stuff: &Stuff) -> Icon {
    match stuff {
        Stuff::Mineral(
            Mineral::Basalt
            | Mineral::Jade
            | Mineral::Ironstone
            | Mineral::Malachite
            | Mineral::Siderite
            | Mineral::Copper
            | Mineral::Galena
            | Mineral::Cobaltite
            | Mineral::Ilmenite
            | Mineral::Chromite
            | Mineral::Wolframite
            | Mineral::Osmium,
        ) => sign::STONE,
        Stuff::Mineral(
            Mineral::Flint
            | Mineral::Obsidian
            | Mineral::Quartz
            | Mineral::Brimstone
            | Mineral::Pyrite
            | Mineral::Cinnabar
            | Mineral::Amethyst
            | Mineral::Corundum
            | Mineral::Moissanite
            | Mineral::Lonsdaleite,
        ) => sign::SHARD,
        Stuff::Mineral(Mineral::Ice | Mineral::Cryolite) => sign::ICE,
        Stuff::Wood(_) => Icon::Tree,
        Stuff::Charge(_) | Stuff::Bullet(_) => sign::SHARD,
        Stuff::Round(_, load) => load_icon(*load),
        Stuff::Placeable(_) => Icon::Workshop,
        Stuff::Backpack(_) => Icon::Pack,
        Stuff::Tissue { class, .. } => match class {
            Class::Glass => sign::SHARD,
            Class::Bone | Class::Antler => Icon::Skeleton,
            Class::Keratin | Class::Cuticle => Icon::Shield,
            Class::Hide => sign::HIDE,
            Class::Wood => Icon::Tree,
            Class::Resin => sign::RESIN,
            Class::Gland => Icon::Blob,
        },
    }
}

/// Returns the icon of a special round of `load`: a pin for piercing, a flare for explosive, a
/// skull for poison, a thermometer for fire, a moon for sleep, a sun for shock.
pub fn load_icon(load: Load) -> Icon {
    match load {
        Load::Plain => sign::SHARD,
        Load::Piercing => Icon::Pierce,
        Load::Explosive => Icon::Radial,
        Load::Poison => Icon::Skull,
        Load::Fire => Icon::Temperature,
        Load::Sleep => Icon::Moon,
        Load::Shock => Icon::Light,
    }
}
