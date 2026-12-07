//! Workshop recipes of light: the hand flashlight and the lead cells that power it, made at a
//! workbench from what the home world gives.
//!
//! The flashlight is a drawn copper tube, a quartz lens and a carborundum emitter. Carborundum,
//! silicon carbide, is made from silica and carbon in the Acheson furnace, so it takes quartz and
//! charcoal, and it was the first crystal seen to give light from a current
//! (https://en.wikipedia.org/wiki/Light-emitting_diode#History). A lead-acid cell is lead plates
//! in sulfuric acid (https://en.wikipedia.org/wiki/Lead–acid_battery): galena, lead sulfide,
//! roasted gives the lead, and the sulfur dioxide of the roast the acid. Copper and quartz lie
//! under every solid world, galena under the home island world.

use super::catalog::{Blueprint, BlueprintOutput, Category, Ingredient, IngredientNeed};
use super::catalog_arms::ore;
use crate::craft::matter::{Device, Mineral, Stuff, WoodKind};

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
];
