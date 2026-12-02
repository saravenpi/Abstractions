//! The kinds the pack groups its rows by: made tools first, then each family of material, each with
//! its name and its icon, and the icon of each material.

use crate::craft::gun::Load;
use crate::craft::matter::{Class, Mineral, Stuff};
use crate::ui::{Icon, sign};

/// A group of the pack.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Kind {
    /// Made tools.
    Tool,
    /// Stones from the ground, and glassy crystal tissue.
    Stone,
    /// Bone and antler.
    Bone,
    /// Horn sheaths and shells.
    Shell,
    /// Skin and sinew, and glands.
    Hide,
    /// Plant fibre and resin.
    Wood,
}

impl Kind {
    /// Returns the kind of a carried material.
    pub fn of(stuff: &Stuff) -> Kind {
        match stuff {
            Stuff::Wood(_) => Kind::Wood,
            Stuff::Mineral(_) | Stuff::Bullet(_) | Stuff::Round(..) => Kind::Stone,
            Stuff::Charge(_) | Stuff::Placeable(_) => Kind::Wood,
            Stuff::Backpack(_) => Kind::Hide,
            Stuff::Tissue { class, .. } => match class {
                Class::Glass => Kind::Stone,
                Class::Bone | Class::Antler => Kind::Bone,
                Class::Keratin | Class::Cuticle => Kind::Shell,
                Class::Hide | Class::Gland => Kind::Hide,
                Class::Wood | Class::Resin => Kind::Wood,
            },
        }
    }
}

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
