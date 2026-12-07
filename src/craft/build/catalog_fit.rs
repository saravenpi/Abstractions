//! Workshop recipes of the ship fittings: a cargo bay of ironstone plate, and radiators whose
//! heat pipes are copper. A hot radiator glows at 1,000 K, so its fins are tungsten from
//! wolframite. The mining laser focuses through a corundum window, sapphire, which bears its heat;
//! the collector is an ironstone boom with a copper winch. What each one spends is shown before
//! it is made, see `craft::fit`.
//!
//! Each takes at least its own mass in ore, a tenth more for the slag and the swarf of smelting
//! and machining it: a 1.2 t cargo bay takes 1.2 t of ironstone and 134 kg of copper. A unit of
//! ore is a tenth of a litre, so the counts run to thousands; the workshop draws them from the
//! hold of the ship at the base, not from the pack.

use super::catalog::{Blueprint, BlueprintOutput, Category, Ingredient};
use super::catalog_arms::ore;
use crate::craft::fit::Fitting;
use crate::craft::matter::{Mineral, Stuff};

/// Returns the recipe `id` called `name`, saying `summary`, of one `fitting` made of `inputs`.
const fn fitting(
    (id, name): (&'static str, &'static str),
    summary: &'static str,
    inputs: &'static [Ingredient],
    fitting: Fitting,
) -> Blueprint {
    Blueprint {
        id,
        name,
        summary,
        category: Category::Base,
        inputs,
        output: BlueprintOutput::Stack {
            stuff: Stuff::Fitting(fitting),
            count: 1,
        },
    }
}

/// The fittings, in the order of [`Fitting::ALL`].
pub(super) const FITS: &[Blueprint] = &[
    fitting(
        ("fit_cargo_bay", "Cargo Bay"),
        "Fits a fixed mount of the ship and opens 16 more slots in its hold. It weighs on the flight.",
        &[ore(Mineral::Ironstone, 2_282), ore(Mineral::Copper, 150)],
        Fitting::CargoBay,
    ),
    fitting(
        ("fit_radiator", "Radiator"),
        "Sheds heat to space from two faces at 500 K. Fits any mount; its pump draws power.",
        &[ore(Mineral::Copper, 67), ore(Mineral::Ironstone, 35)],
        Fitting::Radiator,
    ),
    fitting(
        ("fit_hot_radiator", "Hot Radiator"),
        "Tungsten fins at 1,000 K shed sixteen times the heat of each square metre at 500 K.",
        &[ore(Mineral::Wolframite, 103), ore(Mineral::Copper, 28)],
        Fitting::HotRadiator,
    ),
    fitting(
        ("fit_mining_laser", "Mining Laser"),
        "Spalls rock where it points, fast up close, less far off. Heats the ship while it fires.",
        &[
            ore(Mineral::Copper, 447),
            ore(Mineral::Ironstone, 381),
            ore(Mineral::Quartz, 189),
            ore(Mineral::Corundum, 50),
        ],
        Fitting::MiningLaser,
    ),
    fitting(
        ("fit_collector", "Collector"),
        "Draws loose heaps within 30 m of the ship into its hold, as far as the hold has room.",
        &[ore(Mineral::Ironstone, 419), ore(Mineral::Copper, 67)],
        Fitting::Collector,
    ),
];
