//! Explicit categorized crafting catalog with clear ingredient requirements and gathering hints.

use std::sync::LazyLock;

use super::Figure;
use super::catalog_ammo::ROUNDS;
use super::catalog_arms::ARMS;
use super::catalog_fit::FITS;
use super::catalog_light::LIGHTS;
use super::catalog_picks::PICKS;
use crate::craft::armor::ArmorSlot;
use crate::craft::gun::GunKind;
use crate::craft::matter::{
    Bag, ChargeKind, Class, GLOWCAP, Material, Mineral, PlaceableKind, Stuff, WoodKind,
};

/// Filter tabs shown at the top of the Crafting Workshop.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Category {
    /// Every explicit recipe regardless of affordability.
    #[default]
    All,
    /// Only recipes whose ingredients are currently satisfied in the pack.
    Craftable,
    /// Lumber milling, charcoal, propellant powders and the pickaxes.
    Basics,
    /// Hand weapons, firearms and ammunition.
    Weapons,
    /// Wearable mineral plate and shielded Aegis armor sets, and hide backpacks.
    Armor,
    /// Placeable storage chests, torches and workbenches, the flashlight with its cells, and the
    /// fittings of the ship.
    Base,
}

impl Category {
    /// Ordered filter bar tabs shown in the workshop.
    pub const ALL: [Category; 6] = [
        Category::All,
        Category::Craftable,
        Category::Basics,
        Category::Weapons,
        Category::Armor,
        Category::Base,
    ];

    /// Short display label for the category tab button.
    pub fn label(self) -> &'static str {
        match self {
            Category::All => "All",
            Category::Craftable => "Craftable",
            Category::Basics => "Basics",
            Category::Weapons => "Weapons",
            Category::Armor => "Armour",
            Category::Base => "Base",
        }
    }
}

/// One material slot required by an explicit [`Blueprint`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IngredientNeed {
    /// Exact item variant (`WoodKind::Plank`, `Mineral::Flint`, etc.).
    Exact(Stuff),
    /// Any one mineral from `allowed` (e.g. barrel ore options): the whole count of one of them,
    /// the ore chosen in the workshop when the pack holds it, else the first the pack holds.
    AnyMineral {
        /// Human-readable group name shown on the checklist.
        label: &'static str,
        /// Acceptable minerals, most common first.
        allowed: &'static [Mineral],
        /// Gathering hint when player lacks all allowed minerals.
        hint: &'static str,
    },
    /// Either Spark Powder or Brimstone Powder.
    AnyCharge,
    /// Whichever mineral is currently selected in the bullet mineral selector.
    ChosenMineral,
    /// Hide skinned from any animal, of any grade.
    AnyHide,
    /// A part of any animal of one of `classes`, of any grade.
    AnyPart {
        /// Human-readable group name shown on the checklist.
        label: &'static str,
        /// Acceptable classes, the first shown while the pack carries none.
        classes: &'static [Class],
        /// Gathering hint when the player carries none.
        hint: &'static str,
    },
}

/// One ingredient row of a recipe: requirement and unit count per craft.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Ingredient {
    /// Required material descriptor.
    pub need: IngredientNeed,
    /// Units consumed per single craft.
    pub count: u16,
}

/// Item produced by one craft of a [`Blueprint`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BlueprintOutput {
    /// Fixed discrete stack (`count` units of `stuff`).
    Stack {
        /// Output item variant.
        stuff: Stuff,
        /// Units created per craft.
        count: u16,
    },
    /// Batch of mineral bullets matching the selected bullet mineral.
    ChosenBullet(u16),
    /// A gun whose barrel is the mineral of its second ingredient.
    Firearm(GunKind),
    /// A hand weapon of the catalogue or a pickaxe, its head the mineral of its second ingredient.
    Melee(Figure),
    /// A mineral plate or shielded Aegis armor piece of the mineral of its first ingredient.
    Armor {
        /// Body slot the crafted piece equips into.
        slot: ArmorSlot,
        /// True when fitted with copper coils and a quartz shield emitter.
        shielded: bool,
    },
}

/// Explicit named crafting recipe displayed in the Crafting Workshop.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Blueprint {
    /// Unique stable recipe identifier.
    pub id: &'static str,
    /// Display title.
    pub name: &'static str,
    /// Short utility description for the inspector card.
    pub summary: &'static str,
    /// Workshop category tab.
    pub category: Category,
    /// Required ingredients in display order.
    pub inputs: &'static [Ingredient],
    /// Produced stack or firearm.
    pub output: BlueprintOutput,
}

/// Returns mechanical properties of non-tissue output items.
pub(super) fn output_material(stuff: &Stuff) -> Material {
    match *stuff {
        Stuff::Mineral(m) | Stuff::Bullet(m) => m.material(),
        Stuff::Round(_, load) => load.core().unwrap_or(Mineral::Basalt).material(),
        Stuff::Wood(w) => w.material(),
        Stuff::Charge(c) => c.material(),
        Stuff::Placeable(p) => p.material(),
        Stuff::Backpack(bag) => bag.material(),
        Stuff::Device(device) => device.material(),
        Stuff::Fitting(fitting) => fitting.material(),
        Stuff::Tissue { .. } => WoodKind::Log.material(),
        Stuff::Glowcap => GLOWCAP,
    }
}

/// Returns a helpful location hint telling the player where to obtain `need`.
pub fn missing_hint(need: &IngredientNeed, chosen: Mineral) -> String {
    match *need {
        IngredientNeed::Exact(Stuff::Mineral(m)) => m.where_found(),
        IngredientNeed::ChosenMineral => chosen.where_found(),
        IngredientNeed::Exact(Stuff::Wood(WoodKind::Log)) => "Chop trees".to_string(),
        IngredientNeed::Exact(Stuff::Wood(_)) => "Make it in the Basics tab".to_string(),
        IngredientNeed::Exact(Stuff::Charge(_)) | IngredientNeed::AnyCharge => {
            "Make Spark or Brimstone Powder in the Basics tab".to_string()
        }
        IngredientNeed::Exact(Stuff::Placeable(_) | Stuff::Device(_) | Stuff::Fitting(_)) => {
            "Make it in the Base tab".to_string()
        }
        IngredientNeed::Exact(Stuff::Bullet(_) | Stuff::Round(..)) => {
            "Make it in the Weapons tab".to_string()
        }
        IngredientNeed::Exact(Stuff::Backpack(_)) => "Make it in the Armour tab".to_string(),
        IngredientNeed::AnyHide => "Skin a dead animal with a cutting tool".to_string(),
        IngredientNeed::Exact(Stuff::Tissue { .. }) => "Hunt creatures for parts".to_string(),
        IngredientNeed::Exact(Stuff::Glowcap) => "Pick it from giant fungi in caves".to_string(),
        IngredientNeed::AnyMineral { hint, .. } | IngredientNeed::AnyPart { hint, .. } => {
            hint.to_string()
        }
    }
}

/// Barrels of a pistol, most common first: each sets the gun it makes.
const PISTOL_BARRELS: &[Mineral] = &[
    Mineral::Basalt,
    Mineral::Ironstone,
    Mineral::Copper,
    Mineral::Siderite,
];

/// Barrels of a rifle, most common first: metals and dense ores that hold the pressure.
const RIFLE_BARRELS: &[Mineral] = &[
    Mineral::Ironstone,
    Mineral::Copper,
    Mineral::Cobaltite,
    Mineral::Ilmenite,
    Mineral::Siderite,
];

/// Stones that strike a spark, most common first: any of them makes the same powder.
const SPARK_ORE: &[Mineral] = &[Mineral::Flint, Mineral::Quartz, Mineral::Pyrite];

/// Sulfide ores, most common first: any of them gives the sulfur of the same powder.
const BRIM_ORE: &[Mineral] = &[
    Mineral::Brimstone,
    Mineral::Pyrite,
    Mineral::Galena,
    Mineral::Cinnabar,
];

/// Plate minerals of armor, most common first: each sets the armor it makes.
const ARMOR_PLATES: &[Mineral] = &[
    Mineral::Basalt,
    Mineral::Copper,
    Mineral::Jade,
    Mineral::Ironstone,
    Mineral::Cobaltite,
    Mineral::Ilmenite,
    Mineral::Chromite,
    Mineral::Wolframite,
    Mineral::Siderite,
    Mineral::Corundum,
    Mineral::Osmium,
    Mineral::Moissanite,
    Mineral::Lonsdaleite,
];

/// The plates of an armor piece, `count` of one plate mineral, found as `hint` says.
const fn plates(count: u16, hint: &'static str) -> Ingredient {
    Ingredient {
        need: IngredientNeed::AnyMineral {
            label: "Plate mineral (the ore you choose)",
            allowed: ARMOR_PLATES,
            hint,
        },
        count,
    }
}

/// The quartz emitter of an Aegis piece, `count` crystals: quartz is piezoelectric.
const fn emitter(count: u16) -> Ingredient {
    Ingredient {
        need: IngredientNeed::Exact(Stuff::Mineral(Mineral::Quartz)),
        count,
    }
}

/// The copper coil of an Aegis piece, `count` units.
const fn coil(count: u16) -> Ingredient {
    Ingredient {
        need: IngredientNeed::Exact(Stuff::Mineral(Mineral::Copper)),
        count,
    }
}

/// The recipes made by hand, anywhere: the wood a workbench is built from, the workbench itself,
/// light for the night and the stone pickaxes. Every other recipe needs a station, see
/// [`super::station`].
pub const HAND: [&str; 7] = [
    "planks",
    "sticks",
    "charcoal",
    "torch",
    "workbench",
    "pickaxe_basalt",
    "pickaxe_flint",
];

impl Blueprint {
    /// Returns true when the recipe is made by hand, with no workshop or workbench in reach.
    pub fn by_hand(&self) -> bool {
        HAND.contains(&self.id)
    }
}

/// The explicit crafting recipes of the main catalogue, ordered by category progression.
const CATALOG: &[Blueprint] = &[
    Blueprint {
        id: "planks",
        name: "Wood Planks",
        summary: "Milled lumber boards for chests, grips, and rifle stocks.",
        category: Category::Basics,
        inputs: &[Ingredient {
            need: IngredientNeed::Exact(Stuff::Wood(WoodKind::Log)),
            count: 1,
        }],
        output: BlueprintOutput::Stack {
            stuff: Stuff::Wood(WoodKind::Plank),
            count: 4,
        },
    },
    Blueprint {
        id: "sticks",
        name: "Sticks",
        summary: "Shaped wooden shafts for torches and hand tools.",
        category: Category::Basics,
        inputs: &[Ingredient {
            need: IngredientNeed::Exact(Stuff::Wood(WoodKind::Plank)),
            count: 2,
        }],
        output: BlueprintOutput::Stack {
            stuff: Stuff::Wood(WoodKind::Stick),
            count: 4,
        },
    },
    Blueprint {
        id: "charcoal",
        name: "Charcoal",
        summary: "Slow-charred carbon used in torches and gunpowder.",
        category: Category::Basics,
        inputs: &[Ingredient {
            need: IngredientNeed::Exact(Stuff::Wood(WoodKind::Log)),
            count: 2,
        }],
        output: BlueprintOutput::Stack {
            stuff: Stuff::Wood(WoodKind::Charcoal),
            count: 3,
        },
    },
    Blueprint {
        id: "spark_powder",
        name: "Spark Powder",
        summary: "Fast flint-spark propellant charge for mineral bullets.",
        category: Category::Basics,
        inputs: &[
            Ingredient {
                need: IngredientNeed::Exact(Stuff::Wood(WoodKind::Charcoal)),
                count: 2,
            },
            Ingredient {
                need: IngredientNeed::AnyMineral {
                    label: "Flint, Quartz or Pyrite",
                    allowed: SPARK_ORE,
                    hint: "Break Flint or Quartz rocks, dig Quartz >= 1.0m or Pyrite >= 0.8m",
                },
                count: 1,
            },
        ],
        output: BlueprintOutput::Stack {
            stuff: Stuff::Charge(ChargeKind::SparkPowder),
            count: 4,
        },
    },
    Blueprint {
        id: "brimstone_powder",
        name: "Brimstone Powder",
        summary: "High-yield volcanic gunpowder rich in sulfur.",
        category: Category::Basics,
        inputs: &[
            Ingredient {
                need: IngredientNeed::Exact(Stuff::Wood(WoodKind::Charcoal)),
                count: 2,
            },
            Ingredient {
                need: IngredientNeed::AnyMineral {
                    label: "Brimstone, Pyrite, Galena or Cinnabar",
                    allowed: BRIM_ORE,
                    hint: "Break Brimstone on hot worlds, or dig Pyrite >= 0.8m or Galena >= 1.2m",
                },
                count: 1,
            },
        ],
        output: BlueprintOutput::Stack {
            stuff: Stuff::Charge(ChargeKind::BrimstonePowder),
            count: 6,
        },
    },
    Blueprint {
        id: "chest",
        name: "Storage Chest",
        summary: "Placeable 24-slot container with copper hinges, shared across players in solo, LAN & online.",
        category: Category::Base,
        inputs: &[
            Ingredient {
                need: IngredientNeed::Exact(Stuff::Wood(WoodKind::Plank)),
                count: 8,
            },
            Ingredient {
                need: IngredientNeed::Exact(Stuff::Mineral(Mineral::Copper)),
                count: 2,
            },
        ],
        output: BlueprintOutput::Stack {
            stuff: Stuff::Placeable(PlaceableKind::Chest),
            count: 1,
        },
    },
    Blueprint {
        id: "torch",
        name: "Torch",
        summary: "Flickering campfire torch to light caves, dig sites, and bases.",
        category: Category::Base,
        inputs: &[
            Ingredient {
                need: IngredientNeed::Exact(Stuff::Wood(WoodKind::Stick)),
                count: 1,
            },
            Ingredient {
                need: IngredientNeed::Exact(Stuff::Wood(WoodKind::Charcoal)),
                count: 1,
            },
        ],
        output: BlueprintOutput::Stack {
            stuff: Stuff::Placeable(PlaceableKind::Torch),
            count: 4,
        },
    },
    Blueprint {
        id: "workbench",
        name: "Workbench",
        summary: "Placeable crafting station: aim at it and open the pack to make every recipe.",
        category: Category::Base,
        inputs: &[
            Ingredient {
                need: IngredientNeed::Exact(Stuff::Wood(WoodKind::Plank)),
                count: 6,
            },
            Ingredient {
                need: IngredientNeed::Exact(Stuff::Wood(WoodKind::Stick)),
                count: 2,
            },
        ],
        output: BlueprintOutput::Stack {
            stuff: Stuff::Placeable(PlaceableKind::Workbench),
            count: 1,
        },
    },
    Blueprint {
        id: "bullets",
        name: "Mineral Bullets",
        summary: "Slugs of the ore you choose, with powder, for the pistol, rifle, shotgun and carbine.",
        category: Category::Weapons,
        inputs: &[
            Ingredient {
                need: IngredientNeed::AnyCharge,
                count: 1,
            },
            Ingredient {
                need: IngredientNeed::ChosenMineral,
                count: 1,
            },
        ],
        output: BlueprintOutput::ChosenBullet(8),
    },
    Blueprint {
        id: "flintlock_pistol",
        name: "Flintlock Pistol",
        summary: "One-handed single-shot mineral sidearm. Reliable starter firearm.",
        category: Category::Weapons,
        inputs: &[
            Ingredient {
                need: IngredientNeed::Exact(Stuff::Wood(WoodKind::Plank)),
                count: 2,
            },
            Ingredient {
                need: IngredientNeed::AnyMineral {
                    label: "Basalt, Ironstone, Copper or Siderite",
                    allowed: PISTOL_BARRELS,
                    hint: "Break Basalt on any world, or dig Copper >= 0.6m",
                },
                count: 2,
            },
            Ingredient {
                need: IngredientNeed::Exact(Stuff::Mineral(Mineral::Flint)),
                count: 1,
            },
        ],
        output: BlueprintOutput::Firearm(GunKind::FlintlockPistol),
    },
    Blueprint {
        id: "mineral_rifle",
        name: "Mineral Rifle",
        summary: "High-velocity 4-round bolt-action rifle with quartz sights.",
        category: Category::Weapons,
        inputs: &[
            Ingredient {
                need: IngredientNeed::Exact(Stuff::Wood(WoodKind::Plank)),
                count: 3,
            },
            Ingredient {
                need: IngredientNeed::AnyMineral {
                    label: "Ironstone, Copper, Cobaltite, Ilmenite or Siderite",
                    allowed: RIFLE_BARRELS,
                    hint: "Dig Copper >= 0.6m or Siderite >= 2m on any world",
                },
                count: 3,
            },
            Ingredient {
                need: IngredientNeed::Exact(Stuff::Mineral(Mineral::Quartz)),
                count: 2,
            },
        ],
        output: BlueprintOutput::Firearm(GunKind::MineralRifle),
    },
    Blueprint {
        id: "armor_helmet",
        name: "Mineral Helmet",
        summary: "Head plating of the ore you choose, from Basalt up to Lonsdaleite.",
        category: Category::Armor,
        inputs: &[plates(
            4,
            "Break Basalt on any world; deeper ores make stronger plate",
        )],
        output: BlueprintOutput::Armor {
            slot: ArmorSlot::Head,
            shielded: false,
        },
    },
    Blueprint {
        id: "armor_chestplate",
        name: "Mineral Chestplate",
        summary: "Heavy torso, arm, and wing armour of the ore you choose.",
        category: Category::Armor,
        inputs: &[plates(
            7,
            "Break Basalt on any world; deeper ores make stronger plate",
        )],
        output: BlueprintOutput::Armor {
            slot: ArmorSlot::Chest,
            shielded: false,
        },
    },
    Blueprint {
        id: "armor_greaves",
        name: "Mineral Greaves",
        summary: "Articulated leg plates of the ore you choose.",
        category: Category::Armor,
        inputs: &[plates(
            5,
            "Break Basalt on any world; deeper ores make stronger plate",
        )],
        output: BlueprintOutput::Armor {
            slot: ArmorSlot::Legs,
            shielded: false,
        },
    },
    Blueprint {
        id: "armor_boots",
        name: "Mineral Boots",
        summary: "Reinforced booster boots of the ore you choose.",
        category: Category::Armor,
        inputs: &[plates(
            4,
            "Break Basalt on any world; deeper ores make stronger plate",
        )],
        output: BlueprintOutput::Armor {
            slot: ArmorSlot::Boots,
            shielded: false,
        },
    },
    Blueprint {
        id: "aegis_helmet",
        name: "Aegis Shielded Helmet",
        summary: "Energy-shielded helmet: plate of the ore you choose, a copper coil and a quartz emitter.",
        category: Category::Armor,
        inputs: &[
            plates(
                4,
                "Break Basalt on any world; deeper ores make stronger plate",
            ),
            coil(2),
            emitter(2),
        ],
        output: BlueprintOutput::Armor {
            slot: ArmorSlot::Head,
            shielded: true,
        },
    },
    Blueprint {
        id: "aegis_chestplate",
        name: "Aegis Shielded Chestplate",
        summary: "Primary energy shield reactor chestplate (38% of full Aegis shield capacity).",
        category: Category::Armor,
        inputs: &[
            plates(
                7,
                "Break Basalt on any world; deeper ores make stronger plate",
            ),
            coil(3),
            emitter(3),
        ],
        output: BlueprintOutput::Armor {
            slot: ArmorSlot::Chest,
            shielded: true,
        },
    },
    Blueprint {
        id: "aegis_greaves",
        name: "Aegis Shielded Greaves",
        summary: "Shield-linked leg armour projecting an electric cyan field around the lower frame.",
        category: Category::Armor,
        inputs: &[
            plates(
                5,
                "Break Basalt on any world; deeper ores make stronger plate",
            ),
            coil(2),
            emitter(2),
        ],
        output: BlueprintOutput::Armor {
            slot: ArmorSlot::Legs,
            shielded: true,
        },
    },
    Blueprint {
        id: "aegis_boots",
        name: "Aegis Shielded Boots",
        summary: "Shield-grounded booster boots completing the rechargeable Aegis armour set.",
        category: Category::Armor,
        inputs: &[
            plates(
                4,
                "Break Basalt on any world; deeper ores make stronger plate",
            ),
            coil(2),
            emitter(2),
        ],
        output: BlueprintOutput::Armor {
            slot: ArmorSlot::Boots,
            shielded: true,
        },
    },
    Blueprint {
        id: "bag_satchel",
        name: "Hide Satchel",
        summary: "Small backpack sewn from hide. Worn on the back, it adds one row of 6 slots.",
        category: Category::Armor,
        inputs: &[Ingredient {
            need: IngredientNeed::AnyHide,
            count: 4,
        }],
        output: BlueprintOutput::Stack {
            stuff: Stuff::Backpack(Bag::Satchel),
            count: 1,
        },
    },
    Blueprint {
        id: "bag_rucksack",
        name: "Hide Rucksack",
        summary: "A satchel grown into a rucksack. Worn on the back, it adds two rows of 6 slots.",
        category: Category::Armor,
        inputs: &[
            Ingredient {
                need: IngredientNeed::Exact(Stuff::Backpack(Bag::Satchel)),
                count: 1,
            },
            Ingredient {
                need: IngredientNeed::AnyHide,
                count: 6,
            },
        ],
        output: BlueprintOutput::Stack {
            stuff: Stuff::Backpack(Bag::Rucksack),
            count: 1,
        },
    },
    Blueprint {
        id: "bag_expedition",
        name: "Expedition Pack",
        summary: "Framed pack with a bedroll and side pockets. It adds three rows of 6 slots.",
        category: Category::Armor,
        inputs: &[
            Ingredient {
                need: IngredientNeed::Exact(Stuff::Backpack(Bag::Rucksack)),
                count: 1,
            },
            Ingredient {
                need: IngredientNeed::AnyHide,
                count: 8,
            },
            Ingredient {
                need: IngredientNeed::Exact(Stuff::Wood(WoodKind::Stick)),
                count: 4,
            },
        ],
        output: BlueprintOutput::Stack {
            stuff: Stuff::Backpack(Bag::Expedition),
            count: 1,
        },
    },
];

/// Every blueprint: the main catalogue, the flashlight and its cells, the pickaxes, the weapons of
/// the catalogue of arms, the special rounds, then the ship fittings.
static ALL: LazyLock<Vec<Blueprint>> =
    LazyLock::new(|| [CATALOG, LIGHTS, PICKS, ARMS, ROUNDS, FITS].concat());

/// Returns all explicit blueprints in the Crafting Workshop catalog.
pub fn catalog() -> &'static [Blueprint] {
    &ALL
}
