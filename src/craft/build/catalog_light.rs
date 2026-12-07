//! Workshop recipes of light and power: the hand flashlight, the lead cells that power it and the
//! electric breaker, and the blasting charge, made at a workbench from what the home world gives.
//!
//! The flashlight is a drawn copper tube, a quartz lens and a carborundum emitter. Carborundum,
//! silicon carbide, is made from silica and carbon in the Acheson furnace, so it takes quartz and
//! charcoal, and it was the first crystal seen to give light from a current
//! (https://en.wikipedia.org/wiki/Light-emitting_diode#History). A lead-acid cell is lead plates
//! in sulfuric acid (https://en.wikipedia.org/wiki/Lead–acid_battery): galena, lead sulfide,
//! roasted gives the lead, and the sulfur dioxide of the roast the acid. Copper and quartz lie
//! under every solid world, galena under the home island world.
//!
//! The breaker is a steel body, piston and point of siderite over a motor wound of copper, and
//! weighs what they do. The blasting charge packs brimstone powder behind a fuse of spark powder:
//! blasting powder is black powder, a nitrate with charcoal and sulfur, but no world here gives a
//! nitrate, so the charge burns the strongest powder the robot makes.

use super::catalog::{Blueprint, BlueprintOutput, Category, Ingredient, IngredientNeed};
use super::catalog_arms::ore;
use crate::craft::matter::{
    BLAST_POWDER, BREAKER_COPPER, BREAKER_STEEL, ChargeKind, Device, FUSE_POWDER, Mineral, Stuff,
    WoodKind,
};

/// Returns `count` powders of `kind`.
const fn powder(kind: ChargeKind, count: u16) -> Ingredient {
    Ingredient {
        need: IngredientNeed::Exact(Stuff::Charge(kind)),
        count,
    }
}

/// The recipes of light.
pub(super) const LIGHTS: &[Blueprint] = &[
    Blueprint {
        id: "flashlight",
        name: "Flashlight",
        summary: "Hand light of about 300 lumens in a 30 degree beam. Burns lead cells.",
        category: Category::Base,
        inputs: &[
            ore(Mineral::Copper, 2),
            ore(Mineral::Quartz, 2),
            Ingredient {
                need: IngredientNeed::Exact(Stuff::Wood(WoodKind::Charcoal)),
                count: 1,
            },
        ],
        output: BlueprintOutput::Stack {
            stuff: Stuff::Device(Device::Flashlight),
            count: 1,
        },
    },
    Blueprint {
        id: "lead_cells",
        name: "Lead Cells",
        summary: "Lead-acid cells for the flashlight: each lights it for about an hour and three quarters.",
        category: Category::Base,
        inputs: &[ore(Mineral::Galena, 2)],
        output: BlueprintOutput::Stack {
            stuff: Stuff::Device(Device::Cell),
            count: 2,
        },
    },
    Blueprint {
        id: "breaker",
        name: "Electric Breaker",
        summary: "Demolition hammer of 23 J blows, 1,670 a minute. Draws 1,700 W from lead cells: a cell runs it 18 seconds.",
        category: Category::Base,
        inputs: &[
            ore(Mineral::Siderite, BREAKER_STEEL),
            ore(Mineral::Copper, BREAKER_COPPER),
        ],
        output: BlueprintOutput::Stack {
            stuff: Stuff::Device(Device::Breaker),
            count: 1,
        },
    },
    Blueprint {
        id: "blasting_charge",
        name: "Blasting Charge",
        summary: "0.64 kg of powder behind a 10 second fuse. Laid on the ground, it blows out about 0.45 cubic metres of basalt, two of soil.",
        category: Category::Base,
        inputs: &[
            powder(ChargeKind::BrimstonePowder, BLAST_POWDER),
            powder(ChargeKind::SparkPowder, FUSE_POWDER),
        ],
        output: BlueprintOutput::Stack {
            stuff: Stuff::Device(Device::Blast),
            count: 1,
        },
    },
];
